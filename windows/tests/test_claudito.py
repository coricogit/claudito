"""py -m unittest discover -s windows/tests"""
import contextlib
import datetime as dt
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
import unittest

WINDOWS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, WINDOWS)

import activity  # noqa: E402
import chimes  # noqa: E402
import daylog  # noqa: E402
import focus  # noqa: E402
import fullscreen  # noqa: E402
import gravity  # noqa: E402
import insights  # noqa: E402
import install  # noqa: E402
import limits  # noqa: E402
import planusage  # noqa: E402
import seasons  # noqa: E402
import skins  # noqa: E402
import tray_sprites  # noqa: E402
import ed25519  # noqa: E402
import update_keys  # noqa: E402
import updater  # noqa: E402

HOOK = os.path.join(WINDOWS, "claudito_hook.py")
NOW = 1_000_000.0
BASH = {"tool_name": "Bash", "tool_input": {"command": "make", "description": "Build"}}
GREP = {"tool_name": "Grep", "tool_input": {"pattern": "x"}}


class Hook(unittest.TestCase):
    """Runs the real hook in a process of its own, in an empty folder."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = tmp.name
        self.env = {**os.environ, "LOCALAPPDATA": self.dir, "XDG_RUNTIME_DIR": self.dir}

    def send(self, event, **fields):
        ev = {"hook_event_name": event, "session_id": "s", "cwd": "/x/proj", **fields}
        self.run_hook(json.dumps(ev).encode())
        return self.state()

    def run_hook(self, data):
        r = subprocess.run([sys.executable, HOOK], input=data, env=self.env, capture_output=True, timeout=20)
        self.assertEqual((r.returncode, r.stdout, r.stderr), (0, b"", b""))

    def state(self):
        try:
            with open(os.path.join(self.dir, "claudito", "state.json"), encoding="utf-8") as f:
                return json.load(f)["sessions"]["s"]
        except FileNotFoundError:
            return {}

    def test_idle_notification_is_not_waiting(self):
        self.send("Stop")
        s = self.send("Notification", notification_type="idle_prompt", message="Claude is waiting for your input")
        self.assertEqual(s["mode"], "done")

    def test_idle_notification_without_type(self):
        self.send("Stop")
        self.assertEqual(self.send("Notification", message="Claude is waiting for your input")["mode"], "done")
        self.assertEqual(self.send("Notification", message="Claude needs your permission")["mode"], "waiting")

    def test_informative_notifications(self):
        self.send("UserPromptSubmit")
        for kind in ("auth_success", "agent_completed", "something_new"):
            self.assertEqual(self.send("Notification", notification_type=kind)["mode"], "thinking")

    def test_permission(self):
        self.send("PreToolUse", **BASH)
        s = self.send("PermissionRequest", **BASH)
        self.assertEqual((s["mode"], s["tool"], s["detail"], s["resume"]), ("waiting", "Bash", "Build", "terminal"))
        again = self.send("Notification", notification_type="permission_prompt", message="Claude needs permission")
        self.assertEqual(again, s)   # the reminder changes nothing
        self.assertEqual(self.send("PostToolUse", **BASH)["mode"], "thinking")

    def test_late_pretooluse_does_not_hide_permission(self):
        self.send("PermissionRequest", **BASH)
        self.assertEqual(self.send("PreToolUse", **BASH)["mode"], "waiting")

    def test_parallel_tool_does_not_hide_permission(self):
        self.send("PermissionRequest", **BASH)
        self.assertEqual(self.send("PostToolUse", **GREP)["mode"], "waiting")

    def test_subagent_does_not_hide_permission(self):
        self.send("PermissionRequest", **BASH)
        self.assertEqual(self.send("PreToolUse", agent_id="a1", **GREP)["mode"], "waiting")
        self.assertEqual(self.send("PreToolUse", **GREP)["mode"], "search")   # you said no; it went on

    def test_stop_and_prompt_always_win(self):
        self.send("PermissionRequest", agent_id="a1", **BASH)
        self.assertEqual(self.send("UserPromptSubmit")["mode"], "thinking")
        self.send("PermissionRequest", agent_id="a1", **BASH)
        self.assertEqual(self.send("Stop")["mode"], "done")

    def test_answered_question(self):
        q = {"tool_name": "AskUserQuestion", "tool_input": {"questions": []}}
        self.assertEqual(self.send("PreToolUse", **q)["mode"], "waiting")
        self.assertEqual(self.send("PostToolUse", **q)["mode"], "thinking")

    def test_turn_is_kept(self):
        turn = self.send("UserPromptSubmit")["turn"]
        self.send("PreToolUse", **GREP)
        self.assertEqual(self.send("Stop")["turn"], turn)


    def project(self, cwd, root=None):
        self.env.pop("CLAUDE_PROJECT_DIR", None)
        if root:
            self.env["CLAUDE_PROJECT_DIR"] = root
        return self.send("PreToolUse", **{**GREP, "cwd": cwd})["project"]

    def test_project_is_where_the_session_started(self):
        a = os.path.join(self.dir, "proj")
        os.makedirs(os.path.join(a, "src", "deep"))
        self.assertEqual(self.project(a, root=a), "proj")
        self.assertEqual(self.project(os.path.join(a, "src", "deep"), root=a), "proj")
        self.assertEqual(self.project(a + os.sep), "proj")   # older Claude Code: no variable

    def test_project_of_a_worktree_is_its_repository(self):
        # The desktop app's Code tab: each session in a worktree with a made-up name.
        repo = os.path.join(self.dir, "myrepo")
        wt = os.path.join(repo, ".claude", "worktrees", "brave-otter-1a2b")
        os.makedirs(os.path.join(repo, ".git", "worktrees", "brave-otter-1a2b"))
        os.makedirs(os.path.join(wt, "src"))
        with open(os.path.join(wt, ".git"), "w", encoding="utf-8") as f:
            f.write("gitdir: " + os.path.join(repo, ".git", "worktrees", "brave-otter-1a2b") + "\n")
        self.assertEqual(self.project(wt, root=wt), "myrepo")
        self.assertEqual(self.project(os.path.join(wt, "src"), root=wt), "myrepo")
        sub = os.path.join(self.dir, "plain", "lib")
        os.makedirs(sub)
        with open(os.path.join(sub, ".git"), "w", encoding="utf-8") as f:
            f.write("gitdir: ../.git/modules/lib\n")   # a submodule stays itself
        self.assertEqual(self.project(sub, root=sub), "lib")

    def test_project_of_a_session_started_at_home(self):
        home = os.path.join(self.dir, "someone")
        repo, other = os.path.join(home, "src", "repo"), os.path.join(home, "notes")
        os.makedirs(os.path.join(repo, ".git"))
        os.makedirs(os.path.join(repo, "sub"))
        os.makedirs(other)
        os.makedirs(os.path.join(home, ".git"))   # dotfiles in git: not a project
        self.env.update(USERPROFILE=home, HOME=home)
        self.assertEqual(self.project(home, root=home), "someone")
        self.assertEqual(self.project(os.path.join(repo, "sub"), root=home), "repo")
        self.assertEqual(self.project(other, root=home), "repo")   # it stays
        self.assertEqual(self.project(home, root=home), "repo")

    def log(self):
        try:
            with open(os.path.join(self.dir, "claudito", "hook.log"), encoding="utf-8") as f:
                return f.read()
        except FileNotFoundError:
            return ""

    def test_errors_are_logged_without_the_event(self):
        self.send("Stop")
        self.assertEqual(self.log(), "")
        self.run_hook(b'{"secret-thing": ')
        self.run_hook(b'["secret-thing"]')
        self.assertIn("JSONDecodeError", self.log())
        self.assertIn("AttributeError", self.log())
        self.assertNotIn("secret-thing", self.log())


    # ----- compacting, subagents and the summary of a turn -----
    def test_compact(self):
        self.send("UserPromptSubmit")
        self.assertEqual(self.send("PreCompact", trigger="auto")["mode"], "compact")
        self.assertEqual(self.send("SessionStart", source="compact")["mode"], "thinking")
        self.send("PreCompact", trigger="manual")
        self.assertEqual(self.send("SessionStart", source="compact")["mode"], "idle")
        self.assertEqual(self.send("SessionStart", source="startup")["mode"], "wake")

    def test_subagents(self):
        self.send("PreToolUse", tool_name="Agent", tool_input={"description": "Review"})
        self.send("SubagentStart", agent_id="a1", agent_type="Explore")
        s = self.send("PreToolUse", agent_id="a1", **GREP)
        self.assertEqual((s["mode"], s["detail"]), ("lead", "Review"))   # Claudito goes on leading
        self.assertEqual(s["agents"]["a1"]["mode"], "search")
        self.assertEqual(s["agents"]["a1"]["type"], "Explore")
        self.send("PreToolUse", agent_id="a2", **BASH)
        s = self.send("SubagentStop", agent_id="a1")
        self.assertEqual(list(s["agents"]), ["a2"])
        self.assertNotIn("agents", self.send("SessionEnd"))

    def test_subagent_permission_still_waits(self):
        s = self.send("PermissionRequest", agent_id="a1", **BASH)
        self.assertEqual(s["mode"], "waiting")
        self.assertEqual(self.send("PreToolUse", agent_id="a2", **GREP)["mode"], "waiting")

    def test_stats_of_a_turn(self):
        self.send("UserPromptSubmit")
        edit = {"tool_name": "Edit", "tool_input": {"file_path": "/x/a.py", "old_string": "a\nb\nc", "new_string": "a\nB\nc\nd"}}
        self.send("PostToolUse", **edit)
        self.send("PostToolUse", **edit)
        self.send("PostToolUse", tool_name="Write", tool_input={"file_path": "/x/b.py", "content": "1\n2\n3"})
        self.send("PostToolUse", **BASH)
        self.send("PostToolUseFailure", **BASH)
        s = self.send("Stop")
        self.assertEqual(s["stats"], {"add": 7, "del": 2, "files": ["/x/a.py", "/x/b.py"], "cmds": 1, "errs": 1})
        self.assertNotIn("stats", self.send("UserPromptSubmit"))

    def test_stats_count_while_waiting(self):
        self.send("UserPromptSubmit")
        self.send("PermissionRequest", **BASH)
        s = self.send("PostToolUse", tool_name="Write", tool_input={"file_path": "/x/c", "content": "x"})
        self.assertEqual((s["mode"], s["stats"]["add"]), ("waiting", 1))

class StatusLine(unittest.TestCase):
    def test_many_at_once(self):
        with tempfile.TemporaryDirectory() as d:
            folder = os.path.join(d, "claudito")
            os.makedirs(folder)
            stale = os.path.join(folder, ".statusline-old.tmp")
            open(stale, "w").close()
            os.utime(stale, (time.time() - 600,) * 2)
            env = {**os.environ, "LOCALAPPDATA": d, "XDG_RUNTIME_DIR": d}
            script = os.path.join(WINDOWS, "claudito_statusline.py")
            running = [subprocess.Popen([sys.executable, script], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                        stderr=subprocess.PIPE, env=env) for _ in range(12)]
            for i, p in enumerate(running):
                p.stdin.write(json.dumps({"session_id": str(i), "model": {"display_name": "M"}, "pad": "x" * 50_000}).encode())
                p.stdin.close()
            for p in running:
                self.assertEqual((p.stdout.read().strip(), p.stderr.read(), p.wait(20)), (b"M", b"", 0))
                p.stdout.close()
                p.stderr.close()
            self.assertEqual(os.listdir(folder), ["statusline.json"])
            with open(os.path.join(folder, "statusline.json"), encoding="utf-8") as f:
                self.assertEqual(len(json.load(f)["pad"]), 50_000)


class Limits(unittest.TestCase):
    def rows(self, **kw):
        return limits.rows({"live": {"limits": kw}}, NOW)

    def test_rows(self):
        self.assertEqual(self.rows(five_hour={"percent": 3, "resetsAt": NOW + 60},
                                   seven_day={"percent": 52.4, "resetsAt": None}),
                         [("5 h", 3, NOW + 60), ("7 d", 52.4, None)])
        self.assertEqual(self.rows(five_hour={"percent": 99, "resetsAt": NOW - 1}), [("5 h", 0, None)])
        for nothing in ({}, None, {"live": None}, {"live": {"limits": {"five_hour": {"percent": None}}}}):
            self.assertEqual(limits.rows(nothing, NOW), [])

    def test_strained(self):
        self.assertFalse(limits.strained([]))
        self.assertFalse(limits.strained([("5 h", 79.9, None)]))
        self.assertTrue(limits.strained([("5 h", 3, None), ("7 d", 80, None)]))

    def test_text(self):
        rows = [("5 h", 3, 5), ("7 d", 52.4, None)]
        self.assertEqual(limits.text(rows, lambda at: f"t{at}"), "5 h 3 % (t5) · 7 d 52 %")

    def test_fit(self):
        self.assertEqual(limits.fit(["a", "b"]), "a\nb")
        got = limits.fit(["x" * 200, "tokens", "plan"])
        self.assertEqual(len(got), 127)
        self.assertTrue(got.endswith("…\ntokens\nplan"))


class SessionMode(unittest.TestCase):
    def mode(self, mode, age, status=None, since=None, **kw):
        live = {"status": status, "since": NOW - since} if status else None
        extra = {k: kw.pop(k) for k in ("resume",) if k in kw}
        return activity.session_mode({"mode": mode, "ts": NOW - age, **extra}, NOW, live, **kw)

    def test_accepted_permission(self):
        self.assertEqual(self.mode("waiting", 20, "waiting", 19.9, resume="terminal"), "waiting")
        self.assertEqual(self.mode("waiting", 20, "busy", 5, resume="terminal"), "terminal")

    def test_stale_busy_is_not_an_answer(self):
        self.assertEqual(self.mode("waiting", 5, "busy", 60), "waiting")

    def test_rejected_or_escaped(self):
        self.assertEqual(self.mode("waiting", 20, "idle", 5), "idle")
        self.assertEqual(self.mode("thinking", 20, "idle", 5), "idle")
        self.assertEqual(self.mode("terminal", 900, "idle", 700), "sleep")

    def test_idle_just_before_stop_does_not_flicker(self):
        self.assertEqual(self.mode("thinking", 3, "idle", 0.5), "thinking")
        self.assertEqual(self.mode("waiting", 3, "idle", 0.5), "waiting")
        self.assertEqual(self.mode("thinking", 3, "idle", 1.6), "idle")

    def test_waiting_expires(self):
        self.assertEqual(self.mode("waiting", 1700), "waiting")
        self.assertEqual(self.mode("waiting", 1900), "sleep")
        self.assertEqual(self.mode("waiting", 9000, "waiting", 9000), "waiting")   # still there
        self.assertEqual(self.mode("waiting", 5, gone=True), "sleep")

    def test_long_tool(self):
        self.assertEqual(self.mode("terminal", 2000), "sleep")
        self.assertEqual(self.mode("terminal", 2000, "busy", 2100), "terminal")

    def test_ages(self):
        for mode, age, want in (("done", 3, "done"), ("done", 60, "idle"), ("done", 700, "sleep"),
                                ("wake", 1, "wake"), ("wake", 60, "idle"),
                                ("oops", 1, "oops"), ("oops", 10, "thinking"), ("sleep", 0, "sleep")):
            self.assertEqual(self.mode(mode, age), want, (mode, age))


class Tracker(unittest.TestCase):
    def show(self, t, now=NOW, registry=None, **sessions):
        return t.update(json.dumps({"sessions": sessions}), registry, now)[0]

    def test_desktop_session(self):
        s = {"mode": "waiting", "ts": NOW}
        live = {"status": "waiting", "since": NOW}
        self.assertTrue(self.show(activity.Tracker(), registry={"a": {**live, "desktop": True}}, a=s)["desktop"])
        self.assertFalse(self.show(activity.Tracker(), registry={"a": live}, a=s)["desktop"])
        self.assertFalse(self.show(activity.Tracker(), a=s)["desktop"])

    def test_waiting_beats_newer_work(self):
        v = self.show(activity.Tracker(), a={"mode": "waiting", "ts": NOW - 60, "project": "p"},
                      b={"mode": "build", "ts": NOW})
        self.assertEqual((v["mode"], v["project"]), ("waiting", "p"))

    def test_work_beats_idle(self):
        v = self.show(activity.Tracker(), a={"mode": "build", "ts": NOW - 60}, b={"mode": "done", "ts": NOW - 30})
        self.assertEqual(v["mode"], "build")

    def test_hat_gap(self):
        t = activity.Tracker()
        self.show(t, a={"mode": "build", "detail": "f", "ts": NOW - 1})
        self.assertEqual(self.show(t, a={"mode": "thinking", "ts": NOW})["mode"], "build")
        self.assertEqual(self.show(t, now=NOW + 2, a={"mode": "thinking", "ts": NOW})["mode"], "thinking")

    def test_closed_terminal(self):
        t = activity.Tracker()
        live = {"a": {"status": "waiting", "since": NOW}}
        s = {"mode": "waiting", "ts": NOW}
        self.assertEqual(self.show(t, registry=live, a=s)["mode"], "waiting")
        self.assertEqual(self.show(t, now=NOW + 1, registry={}, a=s)["mode"], "waiting")   # a blip
        self.assertEqual(self.show(t, now=NOW + 6, registry={}, a=s)["mode"], "sleep")

    def test_never_registered_is_not_closed(self):
        v = self.show(activity.Tracker(), registry={}, a={"mode": "build", "ts": NOW})
        self.assertEqual(v["mode"], "build")

    def test_bad_files(self):
        t = activity.Tracker()
        self.show(t, a={"mode": "build", "ts": NOW})
        self.assertEqual(t.update('{"sess', None, NOW)[0]["mode"], "build")
        self.assertEqual(t.update("[]", None, NOW)[0]["mode"], "build")
        self.assertEqual(t.update("", None, NOW)[0]["mode"], "sleep")
        self.assertEqual(t.update('{"sessions": {"a": 3, "b": {"ts": "x"}}}', None, NOW)[0]["mode"], "sleep")


class Registry(unittest.TestCase):
    def test_read(self):
        with tempfile.TemporaryDirectory() as d:
            def put(name, text):
                with open(os.path.join(d, name), "w", encoding="utf-8") as f:
                    f.write(text)
            put("1.json", json.dumps({"sessionId": "a", "status": "busy", "statusUpdatedAt": 5000}))
            put("2.json", json.dumps({"sessionId": "dead", "status": "busy"}))
            put("3.json", "{half")
            put("4.json", "[]")
            put("5.secret.key", "x")
            got = activity.read_registry(d, alive=lambda pid, started: pid != 2)
            self.assertEqual(got, {"a": {"status": "busy", "since": 5.0, "desktop": False, "pid": 1,
                                         "project": "", "name": ""}})
            put("1.json", json.dumps({"sessionId": "a", "status": "busy", "cwd": "C:\\Users\\x\\proyectos\\web\\",
                                      "name": "Arreglar el login"}))
            got = activity.read_registry(d, alive=lambda pid, started: pid == 1)["a"]
            self.assertEqual((got["project"], got["name"]), ("web", "Arreglar el login"))
            put("1.json", json.dumps({"sessionId": "a", "entrypoint": "claude-desktop"}))
            self.assertTrue(activity.read_registry(d, alive=lambda pid, started: pid == 1)["a"]["desktop"])
        self.assertIsNone(activity.read_registry(os.path.join(d, "nope")))

    def test_session_without_hook_events_still_shows(self):
        """A session started before the hooks (or by a Claude Code that doesn't
        run them) is followed through the registry alone."""
        t = activity.Tracker()
        live = {"x": {"status": "busy", "since": NOW - 3, "desktop": True, "pid": 7, "project": "web", "name": ""}}
        view, views = t.update("", live, NOW)
        self.assertEqual((view["mode"], view["project"], view["desktop"]), ("thinking", "web", True))
        live["x"].update(status="waiting", since=NOW - 1)
        self.assertEqual(t.update("", live, NOW)[0]["mode"], "waiting")
        live["x"].update(status="idle", since=NOW - 1)
        self.assertEqual(t.update("", live, NOW)[0]["mode"], "idle")
        live["x"].update(since=NOW - activity.IDLE_SECONDS - 1)
        self.assertEqual(t.update("", live, NOW)[0]["mode"], "sleep")

    def test_registry_wakes_a_resting_session(self):
        """The hook said it was done, then Claude Code got busy with no event."""
        state = json.dumps({"sessions": {"x": {"mode": "done", "ts": NOW - 60}}})
        live = {"x": {"status": "busy", "since": NOW - 2, "desktop": False, "pid": 7, "project": "", "name": ""}}
        self.assertEqual(activity.Tracker().update(state, live, NOW)[0]["mode"], "thinking")

    def test_process_alive(self):
        self.assertTrue(activity.process_alive(os.getpid()))
        p = subprocess.Popen([sys.executable, "-c", ""])
        p.wait()
        if os.name == "nt":
            self.assertFalse(activity.process_alive(p.pid))
            self.assertFalse(activity.process_alive(os.getpid(), "1"))   # reused pid


class Notify(unittest.TestCase):
    def view(self, mode, ts, turn=0):
        return {"s": {"mode": mode, "ts": ts, "turn": turn, "tool": "", "detail": "", "project": ""}}

    def test_waiting_once_after_a_while(self):
        n = activity.Notifier(NOW)
        v = self.view("waiting", NOW + 1)
        self.assertEqual(n.update(v, NOW + 1), [])
        self.assertEqual(n.update(v, NOW + 5), [])
        self.assertEqual([x[0] for x in n.update(v, NOW + 6)], ["waiting"])
        self.assertEqual(n.update(v, NOW + 60), [])

    def test_desktop_app_permissions(self):
        """The app has its own notifications for permissions, not for the rest."""
        for desktop, tool, told in ((True, "PowerShell", False), (True, "AskUserQuestion", True),
                                    (True, "ExitPlanMode", True), (True, "", True), (False, "PowerShell", True)):
            n = activity.Notifier(NOW)
            v = self.view("waiting", NOW + 1)
            v["s"].update(desktop=desktop, tool=tool)
            n.update(v, NOW + 1)
            self.assertEqual(bool(n.update(v, NOW + 9)), told, (desktop, tool))
        n = activity.Notifier(NOW)
        v = self.view("done", NOW + 200, NOW + 100)
        v["s"]["desktop"] = True
        self.assertEqual(len(n.update(v, NOW + 200)), 1)

    def test_answered_at_once(self):
        n = activity.Notifier(NOW)
        n.update(self.view("waiting", NOW + 1), NOW + 1)
        n.update(self.view("terminal", NOW + 1), NOW + 3)
        self.assertEqual(n.update(self.view("terminal", NOW + 1), NOW + 9), [])

    def test_nothing_about_the_past(self):
        n = activity.Notifier(NOW)
        n.update(self.view("waiting", NOW - 100), NOW)
        self.assertEqual(n.update(self.view("waiting", NOW - 100), NOW + 30), [])
        self.assertEqual(n.update(self.view("done", NOW - 2, NOW - 900), NOW), [])

    def test_only_long_tasks(self):
        n = activity.Notifier(NOW)
        self.assertEqual(n.update(self.view("done", NOW + 30, NOW + 1), NOW + 30), [])
        got = n.update(self.view("done", NOW + 200, NOW + 100), NOW + 200)
        self.assertEqual([(k, s) for k, _, s in got], [("done", 100)])
        self.assertEqual(n.update(self.view("done", NOW + 200, NOW + 100), NOW + 201), [])


class FakeApi:
    """Windows: name -> (monitor, rect, caption, class)."""
    SCREENS = {1: (0, 0, 1920, 1080), 2: (1920, 0, 3840, 1080)}

    def __init__(self):
        self.windows = {"buddy": (1, (1700, 900, 1900, 1080), 0, "Qt")}
        self.front = None

    def foreground(self): return self.front
    def monitor(self, h): return self.windows[h][0] if h in self.windows else 2
    def monitor_rect(self, m): return self.SCREENS[m]
    def rect(self, h): return self.windows[h][1]
    def style(self, h): return self.windows[h][2]
    def class_name(self, h): return self.windows[h][3]
    def shown(self, h): return h in self.windows
    def own(self, h): return h == "buddy"


class Fullscreen(unittest.TestCase):
    def setUp(self):
        self.api = FakeApi()
        self.api.windows.update({
            "game": (1, (0, 0, 1920, 1080), 0, "Game"),
            "maximized": (1, (-8, -8, 1928, 1088), fullscreen.WS_CAPTION, "Notepad"),
            "desktop": (1, (0, 0, 3840, 1080), 0, "WorkerW"),
            "other": (2, (1920, 0, 3840, 1080), 0, "Game"),
            "small": (2, (2000, 100, 2400, 500), fullscreen.WS_CAPTION, "Notepad"),
        })
        self.d = fullscreen.Detector(self.api)

    def covered(self, front):
        self.api.front = front
        return self.d.covered("buddy")

    def test_cases(self):
        for front, want in (("game", True), ("maximized", False), ("desktop", False),
                            ("other", False), (None, False), ("buddy", False)):
            self.assertEqual(self.covered(front), want, front)

    def test_game_stays_while_using_the_other_screen(self):
        self.assertTrue(self.covered("game"))
        self.assertTrue(self.covered("small"))
        del self.api.windows["game"]
        self.assertFalse(self.covered("small"))


class Seasons(unittest.TestCase):
    def test_dates(self):
        for month, day, want in ((1, 1, "winter"), (3, 19, "winter"), (3, 20, "spring"), (6, 20, "spring"),
                                 (6, 21, "summer"), (9, 21, "summer"), (9, 22, "autumn"), (11, 23, "autumn"),
                                 (12, 20, "autumn"), (12, 21, "winter"), (12, 31, "winter"), (2, 29, "winter")):
            self.assertEqual(seasons.season_on(dt.date(2028, month, day)), want, (month, day))

    def test_south(self):
        self.assertEqual(seasons.season_on(dt.date(2026, 11, 23), southern=True), "spring")
        self.assertEqual(seasons.season_on(dt.date(2026, 1, 1), southern=True), "summer")
        self.assertIn("AR", seasons.SOUTHERN)
        self.assertNotIn("MX", seasons.SOUTHERN)

    def test_holidays(self):
        on = lambda m, d, country="MX": seasons.holiday_on(dt.date(2026, m, d), country)
        for m, d, want in ((12, 13, "christmas"), (12, 1, "christmas"), (1, 6, "christmas"), (1, 7, ""),
                           (11, 30, ""), (10, 31, "halloween"), (10, 23, ""), (11, 2, "muertos"),
                           (11, 3, ""), (2, 14, "valentine"), (9, 16, "patrias"), (7, 4, "")):
            self.assertEqual(on(m, d), want, (m, d))
        self.assertEqual(on(9, 16, "ES"), "")          # Mexico's only
        self.assertEqual(on(11, 1, "US"), "")          # the Day of the Dead, where it's kept
        self.assertEqual(on(12, 25, "AR"), "christmas")

    def test_tray_sprites(self):
        for sprites, top, last in ((tray_sprites.HATS, tray_sprites.HAT_TOP, 0),
                                   (tray_sprites.OUTFITS, tray_sprites.OUTFIT_TOP, 10)):
            self.assertEqual(set(sprites), set(seasons.SEASONS) | set(seasons.HOLIDAY_NAMES))
            for season, sprite in sprites.items():
                self.assertEqual({len(r) for r in sprite[1]}, {16}, season)
                self.assertEqual(top + len(sprite[1]) - 1, last, season)
                self.assertTrue(list(tray_sprites.pixels(sprite, top)))   # every color is known

    def test_sprites(self):
        """Every season has a hat and an outfit, with even rows and known colors."""
        path = os.path.join(WINDOWS, "qml", "buddy", "sprites.js")
        with open(path, encoding="utf-8") as f:
            text = f.read()
        hats, outfits = text.split("var OUTFITS")
        for part in (hats, outfits.split("\n}\n")[0]):
            for season in seasons.SEASONS + seasons.HOLIDAY_NAMES:
                m = re.search(r"\n  %s: \{(.*?)\n  \}" % season, part, re.S)
                self.assertTrue(m, season)
                colors = set(re.findall(r"(\w): \"#", m[1].split("palette", 1)[1]))
                rows = re.findall(r'^ +"([^"]+)",?$', m[1], re.M)
                self.assertTrue(rows)
                self.assertEqual({len(r) for r in rows}, {26}, season)
                self.assertLessEqual(set("".join(rows)) - {"."}, colors, season)


SIGNER = bytes(range(32))          # a private key for the tests only
STRANGER = bytes(range(1, 33))     # one the installed copies don't trust


def signature(version, setup, secret=SIGNER, signed_version=None):
    digest = hashlib.sha256(setup).hexdigest()
    sig = ed25519.sign(secret, updater.signed_text(signed_version or version, digest))
    return json.dumps({"version": version, "sha256": digest, "signature": sig.hex()})


class Updater(unittest.TestCase):
    SETUP = b"the new installer"

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = os.path.join(tmp.name, "update")
        self.fetched = []
        old = update_keys.KEYS
        update_keys.KEYS = {"main": ed25519.public_key(SIGNER).hex()}
        self.addCleanup(setattr, update_keys, "KEYS", old)

    def release(self, version="1.2.0", asset=(), sig=(), **fields):
        name = f"Claudito-Setup-{version}.exe"
        return {"tag_name": "v" + version, "draft": False, "prerelease": False, "assets": [
            {"name": name, "digest": "sha256:" + hashlib.sha256(self.SETUP).hexdigest(),
             "browser_download_url": f"{updater.DOWNLOADS}v{version}/{name}", **dict(asset)},
            {"name": name + ".sig", "browser_download_url": f"{updater.DOWNLOADS}v{version}/{name}.sig",
             **dict(sig)}], **fields}

    def fetch(self, release, setup=SETUP, sig=None):
        def fetch(url, path):
            self.fetched.append(url)
            if url == updater.LATEST:
                data = json.dumps(release).encode()
            elif url.endswith(".sig"):
                data = (sig if sig is not None else signature(release["tag_name"][1:], self.SETUP)).encode()
            else:
                data = setup
            with open(path, "wb") as f:
                f.write(data)
        return fetch

    def newer(self, release, current="1.1.0"):
        found = updater.newer_release(json.dumps(release), current)
        return found and found[0]

    def test_versions(self):
        self.assertEqual(self.newer(self.release("1.2.0")), "1.2.0")
        self.assertEqual(self.newer(self.release("1.10.0"), "1.9.0"), "1.10.0")
        self.assertEqual(self.newer(self.release("1.1.0.1")), "1.1.0.1")
        for version in ("1.1.0", "1.1", "1.0.9", "0.9", "1.2.0-beta", "next", ""):
            self.assertIsNone(self.newer(self.release(version)), version)

    def test_what_is_not_trusted(self):
        other = "https://github.com/someone/claudito/releases/download/v1.2.0/Claudito-Setup-1.2.0.exe"
        for release in (self.release(asset={"digest": None}), self.release(asset={"digest": "sha256:12"}),
                        self.release(asset={"digest": "md5:" + "0" * 64}), self.release(asset={"name": "other.exe"}),
                        self.release(asset={"browser_download_url": other}), self.release(draft=True),
                        self.release(prerelease=True), {**self.release(), "assets": None},
                        {**self.release(), "assets": [1]}, {**self.release(), "tag_name": None},
                        {**self.release(), "assets": self.release()["assets"][:1]},   # not signed
                        self.release(sig={"browser_download_url": other + ".sig"}),
                        [], None, {"message": "rate limit"}):
            self.assertIsNone(self.newer(release), release)
        self.assertIsNone(updater.newer_release("<html>", "1.1.0"))

    def test_download(self):
        version, path, digest = updater.download("1.1.0", self.dir, fetch=self.fetch(self.release()))
        self.assertEqual((version, updater.sha256(path)), ("1.2.0", digest))
        updater.download("1.1.0", self.dir, fetch=self.fetch(self.release()))
        self.assertEqual(len(self.fetched), 5)   # the installer, only once
        self.assertIsNone(updater.download("1.2.0", self.dir, fetch=self.fetch(self.release())))
        self.assertFalse(os.path.exists(self.dir))

    def test_signature(self):
        version, digest = "1.2.0", hashlib.sha256(self.SETUP).hexdigest()
        self.assertTrue(updater.signature_ok(signature(version, self.SETUP), version, digest))
        for text in (signature(version, self.SETUP, STRANGER),                  # a key nobody trusts
                     signature(version, self.SETUP, signed_version="1.1.0"),    # another version's
                     signature(version, b"another installer"),                  # another file's
                     "", "{}", "[]", '{"signature": "zz"}', '{"signature": ""}'):
            self.assertFalse(updater.signature_ok(text, version, digest), text)
        self.assertFalse(updater.signature_ok(signature(version, self.SETUP), version, digest, keys={}))
        backup = {"main": ed25519.public_key(STRANGER).hex(), "backup": ed25519.public_key(SIGNER).hex()}
        self.assertTrue(updater.signature_ok(signature(version, self.SETUP), version, digest, keys=backup))

    def test_not_signed_by_us(self):
        for sig in (signature("1.2.0", self.SETUP, STRANGER), "not json", "x" * 10_000):
            shutil.rmtree(self.dir, ignore_errors=True)
            self.fetched.clear()
            with self.assertRaises(ValueError):
                updater.download("1.1.0", self.dir, fetch=self.fetch(self.release(), sig=sig))
            self.assertEqual(len(self.fetched), 2)   # the installer isn't even downloaded
        update_keys.KEYS = {}
        shutil.rmtree(self.dir, ignore_errors=True)
        with self.assertRaises(ValueError):          # no keys: no updates
            updater.download("1.1.0", self.dir, fetch=self.fetch(self.release()))

    def test_wrong_file(self):
        with self.assertRaises(ValueError):
            updater.download("1.1.0", self.dir, fetch=self.fetch(self.release(), b"something else"))
        self.assertEqual(sorted(os.listdir(self.dir)), ["latest.json", "signature.json"])

    def test_changed_after_downloading(self):
        _, path, digest = updater.download("1.1.0", self.dir, fetch=self.fetch(self.release()))
        with open(path, "ab") as f:
            f.write(b"!")
        with self.assertRaises(ValueError):
            updater.run(path, digest, "log")

    def test_gives_up(self):
        saved = updater.count_try(updater.count_try("", "1.2.0"), "1.2.0")
        self.assertEqual(updater.tries(saved, "1.2.0"), 2)
        self.assertEqual(updater.tries(saved, "1.3.0"), 0)
        for saved in ("1.2.0:2:2020-01-01", "", None, "1.2.0", "1.2.0:x:" + updater.today()):
            self.assertEqual(updater.tries(saved, "1.2.0"), 0, saved)
        self.assertIsNone(updater.download("1.1.0", self.dir, skip=lambda v: v == "1.2.0",
                                           fetch=self.fetch(self.release())))
        self.assertEqual(self.fetched, [updater.LATEST])

    def test_source_code_is_not_updated(self):
        self.assertEqual(updater.installed_version(), "")

    @unittest.skipUnless(os.name == "nt", "Windows")
    def test_installed_version(self):
        os.makedirs(os.path.join(self.dir, "python"))
        for name, text in (("python/pythonw.exe", ""), ("version.txt", "1.1.0\r\n")):
            with open(os.path.join(self.dir, name), "w", newline="") as f:
                f.write(text)
        self.assertEqual(updater.installed_version(self.dir), "1.1.0")


class Signing(unittest.TestCase):
    # RFC 8032, 7.1, tests 1 and 2: (private key, public key, message, signature)
    VECTORS = (
        ("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60",
         "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a", "",
         "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"),
        ("4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb",
         "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c", "72",
         "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00"),
    )

    @staticmethod
    def sign_tool():
        import importlib.util
        path = os.path.join(os.path.dirname(WINDOWS), "installer", "sign.py")
        spec = importlib.util.spec_from_file_location("claudito_sign", path)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        return mod

    def test_rfc8032(self):
        for secret, public, message, sig in self.VECTORS:
            secret, public, message, sig = map(bytes.fromhex, (secret, public, message, sig))
            self.assertEqual(ed25519.public_key(secret), public)
            self.assertEqual(ed25519.sign(secret, message), sig)
            self.assertTrue(ed25519.verify(public, message, sig))
            self.assertFalse(ed25519.verify(public, message + b"!", sig))
            for i in (0, 31, 32, 63):
                bad = bytearray(sig)
                bad[i] ^= 1
                self.assertFalse(ed25519.verify(public, message, bytes(bad)), i)

    def test_rejects_odd_signatures(self):
        secret, public, message, sig = map(bytes.fromhex, self.VECTORS[0])
        s = int.from_bytes(sig[32:], "little")
        malleable = sig[:32] + (s + ed25519.L).to_bytes(32, "little")   # same signature, S + L
        self.assertFalse(ed25519.verify(public, message, malleable))
        self.assertFalse(ed25519.verify(public, message, sig[:63]))
        self.assertFalse(ed25519.verify(b"\xff" * 32, message, sig))      # not a point
        self.assertFalse(ed25519.verify(public[:31], message, sig))
        self.assertFalse(ed25519.verify("text", message, sig))

    def test_key_file(self):
        tool = self.sign_tool()
        text = tool.lock(SIGNER, "correct horse battery")
        self.assertNotIn(SIGNER.hex(), text)
        self.assertEqual(tool.unlock(text, "correct horse battery"), SIGNER)
        with self.assertRaises(ValueError):
            tool.unlock(text, "wrong horse battery")
        changed = json.loads(text)
        changed["public"] = ed25519.public_key(STRANGER).hex()
        with self.assertRaises(ValueError):
            tool.unlock(json.dumps(changed), "correct horse battery")

    def test_signature_file_is_what_the_updater_reads(self):
        tool = self.sign_tool()
        digest = hashlib.sha256(b"setup").hexdigest()
        text = tool.signature_file(SIGNER, "1.2.0", digest)
        keys = {"main": ed25519.public_key(SIGNER).hex()}
        self.assertTrue(updater.signature_ok(text, "1.2.0", digest, keys=keys))
        self.assertFalse(updater.signature_ok(text, "1.2.1", digest, keys=keys))

    def test_passphrase_file(self):
        tool = self.sign_tool()
        with tempfile.TemporaryDirectory() as d:
            both, one = os.path.join(d, "both.txt"), os.path.join(d, "one.txt")
            with open(both, "w", encoding="utf-8") as f:
                f.write("main.key: a b: c\nbackup.key: xyz\n")
            with open(one, "w", encoding="utf-8") as f:
                f.write("just this one\n")
            self.assertEqual(tool.passphrase_from(both, r"C:\k\main.key"), "a b: c")
            self.assertEqual(tool.passphrase_from(both, "backup.key"), "xyz")
            self.assertEqual(tool.passphrase_from(one, "main.key"), "just this one")
            with self.assertRaises(SystemExit):
                tool.passphrase_from(both, "other.key")

    def test_keys_module(self):
        tool = self.sign_tool()
        text = tool.keys_module({"main": "aa", "backup": "bb"})
        found = {}
        exec(compile(text, "update_keys.py", "exec"), found)
        self.assertEqual(found["KEYS"], {"main": "aa", "backup": "bb"})
        self.assertIn("installer/sign.py keygen", text)   # the rest of the file stays


class Settings(unittest.TestCase):
    def test_nothing_to_change(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, "settings.json")
            with open(path, "w") as f:
                json.dump({"model": "opus", "hooks": {"Stop": [{"hooks": [{"command": "mine"}]}]}}, f)
            with contextlib.redirect_stdout(io.StringIO()):
                install.install_settings(path)
                with open(path) as f:
                    first = f.read()
                os.remove(path + ".claudito-backup")
                install.install_settings(path)
            with open(path) as f:
                self.assertEqual(f.read(), first)
            self.assertIn("mine", first)
            self.assertFalse(os.path.exists(path + ".claudito-backup"))


class Crowd(unittest.TestCase):
    def view(self, sid, mode, ts, **kw):
        return {"session": sid, "mode": mode, "ts": ts, "turn": 0, **kw}

    def test_others_most_urgent_first(self):
        views = {s: self.view(s, m, t) for s, m, t in
                 (("a", "build", 5), ("b", "waiting", 1), ("c", "sleep", 9), ("d", "idle", 8), ("e", "search", 7))}
        others, more = activity.crowd(views, views["b"], limit=2)
        self.assertEqual([v["session"] for v in others], ["e", "a"])
        self.assertEqual(more, 1)   # "d"; the sleeping one doesn't count

    def test_agents_and_stats_in_the_view(self):
        s = {"mode": "lead", "ts": NOW, "agents": {"x": {"mode": "search", "ts": NOW - 5}, "old": {"ts": NOW - 5000},
                                                   "bad": 3},
             "stats": {"add": 3, "files": ["a", "b"]}}
        v = activity.Tracker().update(json.dumps({"sessions": {"s": s}}), {}, NOW)[0]
        self.assertEqual([(a["id"], a["mode"]) for a in v["agents"]], [("x", "search")])
        self.assertEqual(v["stats"], {"add": 3, "del": 0, "files": 2, "cmds": 0, "errs": 0})
        self.assertEqual(activity.agents_of(s, NOW, "sleep"), [])
        self.assertEqual(activity.stats_of({"stats": {}}), {})

    def test_chimes(self):
        c = activity.Chimes(NOW)
        self.assertEqual(c.update({"s": self.view("s", "waiting", NOW - 10)}, NOW), [])   # older than the app
        self.assertEqual(c.update({"s": self.view("s", "waiting", NOW + 1)}, NOW + 1), ["waiting"])
        self.assertEqual(c.update({"s": self.view("s", "waiting", NOW + 1)}, NOW + 2), [])   # once
        quick = self.view("s", "done", NOW + 5, turn=NOW + 2)
        self.assertEqual(c.update({"s": quick}, NOW + 5), [])
        long = self.view("t", "done", NOW + 30, turn=NOW + 2)
        self.assertEqual(c.update({"t": long}, NOW + 30), ["done"])


class Gravity(unittest.TestCase):
    def test_landing(self):
        front = (1, (0, 500, 400, 800))
        behind = (2, (100, 300, 900, 900))
        self.assertEqual(gravity.landing([front, behind], 600, 100, 1040), (300, 2))
        self.assertEqual(gravity.landing([front, behind], 200, 100, 1040), (300, 2))   # the higher edge first
        self.assertEqual(gravity.landing([front, behind], 200, 400, 1040), (500, 1))   # already below the edge of 2
        self.assertEqual(gravity.landing([front, behind], 1000, 100, 1040), (1040, None))   # the taskbar
        cover = (3, (0, 250, 1000, 400))
        self.assertEqual(gravity.landing([cover, behind], 600, 100, 1040), (250, 3))
        self.assertEqual(gravity.landing([cover, behind], 600, 260, 1040), (1040, None))   # the edge of 2 is under 3

    def test_still_there(self):
        w = [(1, (0, 0, 100, 100)), (2, (50, 300, 500, 600))]
        self.assertEqual(gravity.still_there(w, 2, 200, 300), (50, 300, 500, 600))
        self.assertIsNone(gravity.still_there(w, 2, 600, 300))   # moved away from under it
        self.assertIsNone(gravity.still_there(w, 3, 200, 300))   # closed
        self.assertIsNone(gravity.still_there([(1, (0, 0, 900, 900))] + w[1:], 2, 200, 300))   # covered


class Focus(unittest.TestCase):
    def test_goes_up_to_the_terminal(self):
        table = {10: (9, "claude.exe"), 9: (8, "pwsh.exe"), 8: (1, "windowsterminal.exe"), 1: (0, "explorer.exe")}
        wins = {8: [111], 1: [222]}
        self.assertEqual(focus.pick_window(10, table, lambda p: wins.get(p, [])), 111)
        self.assertIsNone(focus.pick_window(99, table, lambda p: wins.get(p, [])))
        loop = {1: (2, "a"), 2: (1, "b")}
        self.assertIsNone(focus.pick_window(1, loop, lambda p: []))


    def test_desktop_app_window(self):
        # The Code tab's claude.exe runs under the desktop app, also claude.exe.
        table = {10: (9, "claude.exe"), 9: (8, "claude.exe"), 8: (1, "claude.exe"), 1: (0, "explorer.exe")}
        names = {p: n for p, (_, n) in table.items()}
        wins = {8: [333], 10: [444]}
        pick = focus.pick_window(10, table, lambda p: [] if focus.skipped(p, 10, names) else wins.get(p, []))
        self.assertEqual(pick, 333)
        self.assertTrue(focus.skipped(9, 10, {9: "pwsh.exe"}))


class DesktopApp(unittest.TestCase):
    def test_scratch_conversation_is_named_after_the_session(self):
        live = {"name": "hola", "since": 1, "status": "idle"}
        self.assertEqual(activity.project_label("scratch-2026-12-14-4d58fa", live), "hola")
        self.assertEqual(activity.project_label("scratch-2026-12-14-4d58fa", None), "Claude")
        self.assertEqual(activity.project_label("claudito", live), "claudito")
        state = json.dumps({"sessions": {"a": {"mode": "build", "ts": 100, "project": "scratch-2026-12-14-4d58fa"}}})
        best, _ = activity.Tracker().update(state, {"a": {**live, "since": 50, "status": "busy",
                                                         "desktop": True, "pid": 1}}, 101)
        self.assertEqual(best["project"], "hola")

    def test_usage_counts_scratch_folders_as_claude(self):
        import compat
        compat.setup_env()
        mod = compat.load_usage()
        path = r"C:\Users\x\AppData\Local\Claude-Data\app\scratch-workspaces\a\b\scratch-2026-12-14-4d58fa"
        self.assertEqual(mod.project_of(path), "Claude")


class PlanUsage(unittest.TestCase):
    ANSWER = {"five_hour": {"utilization": 56.0, "resets_at": "2026-12-14T09:49:59.5+00:00"},
              "seven_day": {"utilization": 80.0, "resets_at": "2026-12-15T17:59:59+00:00"},
              "seven_day_opus": None}

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = tmp.name

    def test_parse(self):
        lims = planusage.parse(self.ANSWER)
        self.assertEqual(lims["five_hour"]["percent"], 56.0)
        self.assertAlmostEqual(lims["five_hour"]["resetsAt"],
                               dt.datetime(2026, 12, 14, 9, 49, 59, 500000, dt.timezone.utc).timestamp())
        self.assertEqual(set(lims), {"five_hour", "seven_day"})
        self.assertEqual(planusage.parse({"five_hour": {"utilization": None}}), {})

    def test_token_is_never_used_expired(self):
        path = os.path.join(self.dir, "c.json")
        with open(path, "w", encoding="utf-8") as f:
            json.dump({"claudeAiOauth": {"accessToken": "t", "expiresAt": 2_000_000}}, f)
        self.assertEqual(planusage.token(1000, path), "t")
        self.assertIsNone(planusage.token(1990, path))   # about to expire: Claude Code refreshes it
        self.assertIsNone(planusage.token(0, os.path.join(self.dir, "none.json")))

    def test_asks_now_and_then(self):
        asked = []
        tok = ["t"]

        def ask(t):
            asked.append(t)
            if len(asked) == 2:
                raise OSError("offline")
            return self.ANSWER

        cache = os.path.join(self.dir, "plan.json")
        p = planusage.PlanUsage(cache, ask=ask, token_of=lambda now: tok[0])
        lims, at = p.latest(1000)
        self.assertEqual((lims["seven_day"]["percent"], at, len(asked)), (80.0, 1000, 1))
        p.latest(1100)
        self.assertEqual(len(asked), 1)                     # too soon
        lims, at = p.latest(1300)                           # fails: keeps the last answer
        self.assertEqual((len(asked), at), (2, 1000))
        p.latest(1300 + planusage.EVERY)
        self.assertEqual(len(asked), 2)                     # waits longer after a failure
        p.latest(1300 + planusage.AFTER_ERROR)
        self.assertEqual(len(asked), 3)
        again = planusage.PlanUsage(cache, ask=ask, token_of=lambda now: "t")   # after a restart
        again.latest(1300 + planusage.AFTER_ERROR + 10)
        self.assertEqual(len(asked), 3)
        tok[0] = None
        empty = planusage.PlanUsage(os.path.join(self.dir, "other.json"), ask=ask, token_of=lambda now: None)
        self.assertEqual(empty.latest(5000), ({}, None))

    def test_says_why_after_failing_in_a_row(self):
        import urllib.error
        errors = [OSError("offline"), urllib.error.HTTPError(planusage.URL, 401, "no", {}, None),
                  urllib.error.HTTPError(planusage.URL, 503, "busy", {}, None), ValueError("json")]
        self.assertEqual([planusage.failure_kind(e) for e in errors], ["offline", "signin", "server", "answer"])
        answers = [self.ANSWER, errors[0], errors[0], errors[1], self.ANSWER, errors[1]]

        def ask(tok):
            a = answers.pop(0)
            if isinstance(a, Exception):
                raise a
            return a

        cache = os.path.join(self.dir, "plan.json")
        p = planusage.PlanUsage(cache, ask=ask, token_of=lambda now: "t")
        t = 1000
        p.latest(t)
        self.assertIsNone(p.problem())
        for _ in range(planusage.PROBLEM_AFTER - 1):
            t += planusage.AFTER_ERROR
            p.latest(t)
            self.assertIsNone(p.problem())                  # a failure or two is nothing to tell
        first = t - planusage.AFTER_ERROR * (planusage.PROBLEM_AFTER - 2)
        t += planusage.AFTER_ERROR
        p.latest(t)
        self.assertEqual(p.problem(), {"kind": "signin", "since": first, "failures": 3})   # the last reason
        self.assertEqual(planusage.PlanUsage(cache).problem(), p.problem())               # after a restart
        t += planusage.AFTER_ERROR
        p.latest(t)
        self.assertIsNone(p.problem())                      # one answer clears it
        t += planusage.EVERY
        p.latest(t)
        self.assertIsNone(p.problem())                      # counting starts again

    def test_merge(self):
        fetched = {"five_hour": {"percent": 56, "resetsAt": 9000}}
        live = planusage.merge(None, fetched, 1000, 1010)    # the desktop app only
        self.assertEqual((live["updated"], live["limits"]["five_hour"]["percent"], live["limitsUpdated"]),
                         (None, 56, 1000))
        own = {"updated": 1005, "limits": {"five_hour": {"percent": 50, "resetsAt": 9000}}}
        self.assertEqual(planusage.merge(own, fetched, 1000, 1010)["limits"]["five_hour"]["percent"], 50)
        old = {"updated": 100, "limits": {"five_hour": {"percent": 40, "resetsAt": 9000}}, "model": "m"}
        merged = planusage.merge(old, fetched, 1000, 1010)
        self.assertEqual((merged["limits"]["five_hour"]["percent"], merged["model"], merged["updated"]), (56, "m", 100))
        self.assertIsNone(planusage.merge(None, {}, None, 1010))
        self.assertEqual(limits.rows({"live": live}, now=1010), [("5 h", 56, 9000)])


class SkinsAndSounds(unittest.TestCase):
    def test_skins(self):
        self.assertEqual(skins.colors("nope"), skins.SKINS["coral"])
        c = skins.colors("accent", "#336699")
        self.assertEqual(c["front"], "#336699")
        self.assertEqual(skins.colors("accent"), skins.SKINS["coral"])   # no accent colour found
        for name in skins.SKINS:
            self.assertEqual(set(skins.colors(name)), {"front", "side", "top", "bottom"})

    def test_sounds_are_wav(self):
        with tempfile.TemporaryDirectory() as d:
            c = chimes.Chimes(d)
            for name in chimes.TUNES:
                with open(c.path(name), "rb") as f:
                    data = f.read()
                self.assertEqual(data[:4], b"RIFF")
                self.assertEqual(c.path(name), c.path(name))

    def test_closest_limit(self):
        self.assertEqual(limits.closest([]), {})
        self.assertEqual(limits.closest([("5 h", 40, 10), ("7 d", 100, 99)]), {"pct": 100, "resetsAt": 99})


class UsageActivity(unittest.TestCase):
    def test_streak_and_achievements(self):
        sys.path.insert(0, WINDOWS)
        import compat
        compat.setup_env()
        mod = compat.load_script("claudito-usage")
        today = dt.date.today()

        def day(n):
            return (today - dt.timedelta(days=n)).isoformat()

        c = {"in": 0, "out": 400_000, "cacheW": 0, "cacheR": 0, "msgs": 3}
        entries = [{"days": {day(n): {"p": {"m": c}} for n in (1, 2, 3, 10, 11)}, "sessions": {}}]
        night = dt.datetime.combine(today, dt.time(3, 0)).timestamp()
        sessions = {"s": {"first": night - 4 * 3600, "last": night}}
        a = mod.activity(entries, sessions, today)
        self.assertEqual(len(a["calendar"]), mod.CALENDAR_DAYS)
        self.assertEqual(a["calendar"][-2]["out"], 400_000)
        self.assertEqual((a["streak"], a["best"]), (3, 3))   # today has nothing yet: counts from yesterday
        got = {x["id"]: x["got"] for x in a["achievements"]}
        self.assertEqual(got, {"streak7": False, "million": True, "sessions100": False, "nightOwl": True, "marathon": True})


# ---------- Brought from Omarchy 1.3: windows/insights.py is the same file ----------

class LimitWarning(unittest.TestCase):
    RESET = NOW + 2 * 3600

    def samples(self, *points):
        out = []
        for ago, pct in points:
            out = insights.record(out, NOW - ago, pct, self.RESET)
        return out

    def test_pace_reaching_it_soon_warns_with_the_time(self):
        s = self.samples((1200, 50), (600, 60))   # 60 %/hour: 100 % in 30 min
        w = insights.limit_warning(s, NOW, 70, self.RESET, None)
        self.assertAlmostEqual(w["at"], NOW + 30 * 60, delta=1)
        self.assertEqual((w["pct"], w["resetsAt"]), (70, self.RESET))

    def test_slow_pace_waits_for_90(self):
        s = self.samples((1200, 50), (600, 51))
        self.assertIsNone(insights.limit_warning(s, NOW, 52, self.RESET, None))
        w = insights.limit_warning([], NOW, 91, self.RESET, None)
        self.assertEqual((w["pct"], w["at"]), (91, None))

    def test_once_per_window(self):
        self.assertIsNone(insights.limit_warning([], NOW, 95, self.RESET, self.RESET + 30))
        self.assertIsNotNone(insights.limit_warning([], NOW, 95, self.RESET, self.RESET - 5 * 3600))

    def test_nothing_to_warn_about(self):
        self.assertIsNone(insights.limit_warning([], NOW, 100, self.RESET, None))   # already there
        self.assertIsNone(insights.limit_warning([], NOW, 95, None, None))
        self.assertIsNone(insights.limit_warning([], NOW, None, self.RESET, None))



class WeekPace(unittest.TestCase):
    def test_even_pace_halfway(self):
        p = insights.week_pace(50, NOW + 3.5 * 86400, NOW)
        self.assertEqual((p["expected"], p["ahead"], p["daysLeft"]), (50.0, 0.0, 3.5))
        self.assertAlmostEqual(p["perDay"], 50 / 3.5, places=1)

    def test_ahead_warns_once_per_week(self):
        reset = NOW + 3.5 * 86400
        w = insights.week_warning(62, reset, NOW, None)
        self.assertEqual((w["pct"], w["ahead"], w["resetsAt"]), (62, 12.0, reset))
        self.assertIsNone(insights.week_warning(62, reset, NOW, reset + 30))
        self.assertIsNone(insights.week_warning(55, reset, NOW, None))    # only 5 points over
        self.assertIsNone(insights.week_warning(20, NOW + 6.5 * 86400, NOW, None))   # too early to tell

    def test_nothing_to_go_by(self):
        self.assertIsNone(insights.week_pace(50, None, NOW))
        self.assertIsNone(insights.week_pace(50, NOW - 1, NOW))
        self.assertIsNone(insights.week_pace(None, NOW + 60, NOW))
        self.assertIsNone(insights.week_warning(100, NOW + 86400, NOW, None))
        self.assertEqual(insights.week_pace(100, NOW + 86400, NOW)["perDay"], 0.0)



class Forecast(unittest.TestCase):
    RESET = NOW + 4 * 3600

    def samples(self, *points):
        out = []
        for ago, pct in points:
            out = insights.record(out, NOW - ago, pct, self.RESET)
        return out

    def test_before_reset(self):
        s = self.samples((1200, 10), (600, 16))
        f = insights.forecast(s, NOW, 22, self.RESET)
        self.assertAlmostEqual(f["perHour"], 36.0)
        self.assertAlmostEqual(f["at"], NOW + 78 / 36 * 3600, delta=1)
        self.assertTrue(f["beforeReset"])

    def test_after_reset(self):
        s = self.samples((1800, 10))
        f = insights.forecast(s, NOW, 12, self.RESET)
        self.assertFalse(f["beforeReset"])

    def test_not_climbing_or_too_little(self):
        self.assertIsNone(insights.forecast(self.samples((1200, 30)), NOW, 30, self.RESET))
        self.assertIsNone(insights.forecast(self.samples((60, 10)), NOW, 20, self.RESET))
        self.assertIsNone(insights.forecast([], NOW, 20, self.RESET))
        self.assertIsNone(insights.forecast(self.samples((1200, 10)), NOW, 100, self.RESET))

    def test_ignores_the_last_window(self):
        old = insights.record([], NOW - 1200, 90, NOW - 600)
        self.assertIsNone(insights.forecast(old, NOW, 5, self.RESET))

    def test_record_drops_old_bad_and_repeated(self):
        s = [[NOW - 7 * 3600, 1, None], "junk", [NOW - 30, 5, None]]
        s = insights.record(s, NOW, 5, None)
        self.assertEqual(s, [[NOW - 30, 5, None]])
        self.assertEqual(insights.record(s, NOW, None, None), s)


class Day(unittest.TestCase):
    def setUp(self):
        self.t = time.mktime(dt.datetime(2026, 12, 4, 10, 0).timetuple())

    def run_modes(self, *steps):
        log = None
        for offset, mode, project in steps:
            log = insights.track(log, self.t + offset, mode, project)
        return log

    def test_stretches_and_totals(self):
        log = self.run_modes((0, "build", "a"), (60, "build", "a"), (60, "search", "a"),
                             (100, "thinking", "a"), (120, "idle", "a"), (500, "build", "b"))
        self.assertEqual([s[2:4] for s in log["spans"]], [["build", "a"], ["search", "a"], ["build", "b"]])
        self.assertEqual(log["spans"][1][:2], [self.t + 60, self.t + 100])
        totals = insights.summary(log, self.t + 600)["totals"]
        self.assertEqual(totals, {"build": 61, "search": 40})

    def test_sessions_side_by_side(self):
        log = None
        for offset, a_mode, b_mode in ((0, "build", "search"), (60, "build", "search"), (120, "idle", "search"),
                                       (180, "idle", "idle")):
            log = insights.track_all(log, self.t + offset, {"A": {"mode": a_mode, "project": "x"},
                                                           "B": {"mode": b_mode, "project": "y"}})
        self.assertEqual(sorted((s[4], s[2], s[1] - s[0]) for s in log["spans"]),
                         [("A", "build", 60), ("B", "search", 120)])
        day = insights.summary(log, self.t + 200)
        self.assertEqual(day["totals"], {"build": 60, "search": 120})
        self.assertEqual(day["seconds"], 120)   # wall time: the overlap counts once

    def test_a_closed_session_stops(self):
        log = insights.track_all(None, self.t, {"A": {"mode": "build", "project": ""}})
        log = insights.track_all(log, self.t + 60, {})
        self.assertEqual(log["open"], {})
        log = insights.track_all(log, self.t + 600, {"A": {"mode": "build", "project": ""}})
        self.assertEqual(len(log["spans"]), 2)

    def test_old_log_and_wall_time(self):
        log = {"date": insights.day_of(self.t), "spans": [[self.t, self.t + 50, "build", "a"]], "open": True}
        log = insights.track(log, self.t + 60, "build", "a", "S")
        self.assertEqual(len(log["spans"]), 2)
        spans = [{"start": 0, "end": 10}, {"start": 5, "end": 20}, {"start": 30, "end": 40}]
        self.assertEqual(insights.wall_seconds(spans), 30)

    def test_short_gap_joins(self):
        log = self.run_modes((0, "build", "a"), (30, "build", "a"), (40, "idle", "a"), (50, "build", "a"))
        self.assertEqual(len(log["spans"]), 1)

    def test_new_day(self):
        log = self.run_modes((0, "build", "a"))
        log = insights.track(log, self.t + 86400, "plan", "a")
        self.assertEqual([s[2] for s in log["spans"]], ["plan"])
        self.assertEqual(insights.summary(log, self.t)["spans"], [])

    def test_bad_log(self):
        log = {"date": insights.day_of(self.t), "spans": [[1, "x", "build", "a"], [self.t, self.t + 5, "evil", "a"], "junk"]}
        self.assertEqual(insights.summary(log, self.t)["spans"], [])


class AnnotateUsage(unittest.TestCase):
    """limits.annotate and limits.warnings: what the Windows panel and toasts get."""
    def usage(self, five, week=None, five_reset=NOW + 2 * 3600, week_reset=NOW + 3 * 86400):
        lims = {"five_hour": {"percent": five, "resetsAt": five_reset}}
        if week is not None:
            lims["seven_day"] = {"percent": week, "resetsAt": week_reset}
        return {"live": {"limits": lims}}

    def test_forecast_and_pace(self):
        samples = []
        for ago, pct in ((1500, 40), (900, 50)):
            _, samples = limits.annotate(self.usage(pct), samples, NOW - ago)
        u, samples = limits.annotate(self.usage(60, 80), samples, NOW)
        f = u["live"]["limits"]["five_hour"]["forecast"]
        self.assertTrue(f["beforeReset"])
        self.assertAlmostEqual(f["at"], NOW + 40 / 20 * 1500, delta=1)
        pace = u["live"]["limits"]["seven_day"]["pace"]
        self.assertAlmostEqual(pace["expected"], 100 * 4 / 7, delta=0.1)
        self.assertGreater(pace["ahead"], 20)

    def test_nothing_to_go_on(self):
        self.assertEqual(limits.annotate({}, [], NOW), ({}, []))
        u, s = limits.annotate({"live": None}, [[1, 2, 3]], NOW)
        self.assertEqual(s, [[1, 2, 3]])

    def test_warnings_once_per_window(self):
        u = self.usage(92, 85, week_reset=NOW + 3 * 86400)
        got = limits.warnings(u, [], NOW, 0, 0)
        self.assertEqual([k for k, _ in got], ["limit", "week"])
        self.assertEqual(limits.warnings(u, [], NOW, NOW + 2 * 3600, NOW + 3 * 86400), [])
        self.assertEqual(limits.warnings(self.usage(30, 10), [], NOW, 0, 0), [])

    def test_running_out_only_before_the_reset(self):
        u = self.usage(60)
        five = u["live"]["limits"]["five_hour"]
        five["forecast"] = {"at": NOW + 600, "beforeReset": True}
        self.assertEqual(limits.running_out(u, NOW)["at"], NOW + 600)
        self.assertIsNone(limits.running_out(u, NOW + 601))
        five["forecast"] = {"at": NOW + 3 * 3600, "beforeReset": False}
        self.assertIsNone(limits.running_out(u, NOW))
        for bad in ({}, {"live": None}, {"live": {"limits": {"five_hour": {"forecast": None}}}}, None):
            self.assertIsNone(limits.running_out(bad, NOW))


class Games(unittest.TestCase):
    def test_paths(self):
        for path, want in ((r"C:\Program Files (x86)\Steam\steamapps\common\Hades\Hades.exe", True),
                           (r"F:\Riot Games\VALORANT\live\VALORANT.exe", True),
                           (r"C:\Users\x\AppData\Local\Epic Games\Launcher\EpicGamesLauncher.exe", False),
                           (r"F:\Riot Games\Riot Client\RiotClientServices.exe", False),
                           (r"C:\Program Files (x86)\Steam\steam.exe", False),
                           ("", False)):
            self.assertEqual(fullscreen.is_game(path), want, path)

    def test_windowed_game_hides_only_when_asked(self):
        api = FakeApi()
        api.windows["windowed"] = (1, (100, 100, 900, 700), fullscreen.WS_CAPTION, "UnityWndClass")
        api.path = lambda h: r"D:\SteamLibrary\steamapps\common\Game\Game.exe" if h == "windowed" else ""
        d = fullscreen.Detector(api)
        api.front = "windowed"
        self.assertFalse(d.covered("buddy", full=True, games=False))
        self.assertTrue(d.covered("buddy", full=True, games=True))
        self.assertTrue(d.covered("buddy", full=False, games=True))
        self.assertFalse(d.covered("buddy", full=False, games=False))


class DayFromTranscripts(unittest.TestCase):
    """daylog: today's timeline rebuilt from the transcripts."""
    T0 = dt.datetime(2026, 12, 12, 10, 0, tzinfo=dt.timezone.utc).timestamp()

    def line(self, sec, kind, tool=None, result=False, sid="s1", cwd=r"C:\src\barra", side=False):
        ts = dt.datetime.fromtimestamp(self.T0 + sec, dt.timezone.utc).isoformat().replace("+00:00", "Z")
        if kind == "assistant":
            content = [{"type": "tool_use", "name": tool}] if tool else [{"type": "text", "text": "ok"}]
        else:
            content = [{"type": "tool_result", "tool_use_id": "x"}] if result else "hola"
        return json.dumps({"type": kind, "timestamp": ts, "sessionId": sid, "cwd": cwd, "isSidechain": side,
                           "message": {"role": kind, "content": content}})

    def test_turn(self):
        lines = [self.line(0, "user"),                       # you ask
                 self.line(10, "assistant", "Bash"),         # 10 s thinking, then a command
                 self.line(70, "user", result=True),         # the command took 60 s
                 self.line(80, "assistant", "Edit"),         # 10 s thinking, then an edit
                 self.line(85, "user", result=True),
                 self.line(95, "assistant"),                 # answers
                 self.line(400, "user"),                     # you, 5 min later: not work
                 self.line(405, "assistant", "Read", side=True)]   # subagents are skipped
        spans = daylog.spans_of(daylog.events(lines), 0, self.T0 + 10**6)
        self.assertEqual([(round(a - self.T0), round(b - self.T0), m) for a, b, m, _, _ in spans],
                         [(0, 10, "thinking"), (10, 70, "terminal"), (70, 80, "thinking"),
                          (80, 85, "build"), (85, 95, "thinking")])
        self.assertEqual(spans[0][3], "barra")

    def test_long_gap_and_day_edges(self):
        lines = [self.line(0, "assistant", "Bash"), self.line(1000, "user", result=True),
                 self.line(1010, "assistant")]
        spans = daylog.spans_of(daylog.events(lines), self.T0 + 1005, self.T0 + 1008)
        self.assertEqual([(round(a - self.T0), round(b - self.T0)) for a, b, *_ in spans], [(1005, 1008)])

    def test_modes(self):
        for tool, mode in (("Read", "search"), ("Write", "build"), ("PowerShell", "terminal"), ("WebSearch", "explore"),
                           ("Agent", "lead"), ("TodoWrite", "plan"), ("mcp__x__y", "create"), ("Other", "work")):
            self.assertEqual(daylog.mode_for_tool(tool), mode)

    def test_today_reads_only_todays_files(self):
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "a.jsonl")
            with open(p, "w", encoding="utf-8") as f:
                f.write("\n".join([self.line(0, "user"), self.line(30, "assistant")]))
            now = self.T0 + 60
            os.utime(p, (now, now))
            log = daylog.today([p], now)
            self.assertEqual(insights.summary(log, now)["seconds"], 30)
            old = now - 3 * 86400
            os.utime(p, (old, old))
            daylog._cache.clear()
            self.assertEqual(daylog.today([p], now)["spans"], [])


@unittest.skipUnless(os.name == "nt", "the fcntl shim is for Windows")
class FlockShim(unittest.TestCase):
    def setUp(self):
        import compat
        compat._install_fcntl_shim()
        import fcntl
        self.compat, self.fcntl = compat, fcntl
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.path = os.path.join(tmp.name, "lock")

    def test_waits_for_the_lock(self):
        import threading
        fcntl = self.fcntl
        with open(self.path, "w") as a, open(self.path, "w") as b:
            fcntl.flock(a, fcntl.LOCK_EX)
            with self.assertRaises(OSError):
                fcntl.flock(b, fcntl.LOCK_EX | fcntl.LOCK_NB)
            timer = threading.Timer(0.3, lambda: fcntl.flock(a, fcntl.LOCK_UN))
            timer.start()
            start = time.monotonic()
            fcntl.flock(b, fcntl.LOCK_EX)   # blocks until the other lets go
            self.assertGreaterEqual(time.monotonic() - start, 0.2)
            timer.join()
            fcntl.flock(b, fcntl.LOCK_UN)

    def test_gives_up_in_the_end(self):
        fcntl = self.fcntl
        old, self.compat.LOCK_TIMEOUT = self.compat.LOCK_TIMEOUT, 0.2
        self.addCleanup(setattr, self.compat, "LOCK_TIMEOUT", old)
        with open(self.path, "w") as a, open(self.path, "w") as b:
            fcntl.flock(a, fcntl.LOCK_EX)
            with self.assertRaises(OSError):
                fcntl.flock(b, fcntl.LOCK_EX)
            fcntl.flock(a, fcntl.LOCK_UN)


class Tasks(unittest.TestCase):
    """The to-do list behind "task 2 of 3"."""

    setUp, send, run_hook, state = Hook.setUp, Hook.send, Hook.run_hook, Hook.state

    def done(self, tool, args, answer=None, **more):
        return self.send("PostToolUse", tool_name=tool, tool_input=args, tool_response=answer, **more).get("tasks", {})

    def test_todo_write(self):
        todos = [{"content": c, "status": st} for c, st in (("a", "completed"), ("b", "in_progress"), ("c", "pending"))]
        self.done("TodoWrite", {"todos": todos})
        self.assertEqual(activity.tasks_of(self.state()), {"done": 1, "total": 3})

    def test_task_tools(self):
        self.done("TaskCreate", {"subject": "a"}, {"task": {"id": "1", "subject": "a"}})
        self.done("TaskCreate", {"subject": "b"}, "Task #2 created successfully: b")
        self.assertEqual(self.done("TaskUpdate", {"taskId": "1", "status": "completed"}),
                         {"1": "completed", "2": "pending"})
        self.done("TaskUpdate", {"taskId": "9", "status": "completed"})   # never seen being created
        self.done("TaskCreate", {"subject": "c"}, {"task": {"id": "3"}}, agent_id="sub")
        self.assertEqual(self.done("TaskUpdate", {"taskId": "2", "status": "deleted"}), {"1": "completed"})
        self.assertEqual(self.send("UserPromptSubmit").get("tasks", {}), {})   # all of it was finished

    def test_no_list(self):
        self.assertEqual(activity.tasks_of({}), {})
        self.assertEqual(activity.tasks_of({"tasks": "x"}), {})


ANSWER = os.path.join(WINDOWS, "claudito_answer.py")


class Answers(unittest.TestCase):
    """Permission requests answered from Claudito, through the real hook."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = tmp.name
        self.folder = os.path.join(self.dir, "claudito")
        self.asks = os.path.join(self.folder, "ask")
        self.env = {**os.environ, "LOCALAPPDATA": self.dir, "XDG_RUNTIME_DIR": self.dir}
        os.makedirs(self.folder)
        self.switch(True)
        with open(os.path.join(self.folder, "app.lock"), "w") as f:   # Claudito is open: this test's pid
            f.write(f"{os.getpid()}\nClaudito\nhost\n")
        for key in ("XDG_RUNTIME_DIR", "LOCALAPPDATA"):   # never the real folder
            old = os.environ.get(key)
            os.environ[key] = self.dir
            self.addCleanup(lambda k=key, o=old: os.environ.__setitem__(k, o) if o is not None
                            else os.environ.pop(k, None))

    def switch(self, on):
        path = os.path.join(self.folder, "answer.on")
        if on:
            open(path, "w").close()
        elif os.path.exists(path):
            os.unlink(path)

    def ask(self, command="echo x"):
        p = subprocess.Popen([sys.executable, ANSWER], env=self.env,
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.addCleanup(lambda: p.poll() is None and p.kill())
        p.stdin.write(json.dumps({"hook_event_name": "PermissionRequest", "session_id": "s", "tool_name": "Bash",
                                  "tool_input": {"command": command}}).encode())
        p.stdin.close()
        p.stdin = None
        for _ in range(200):
            found = [n[:-5] for n in os.listdir(self.asks) if re.fullmatch(r"[0-9a-f]{32}\.json", n)] \
                if os.path.isdir(self.asks) else []
            if found:
                return p, found[0]
            if p.poll() is not None:
                break
            time.sleep(0.05)
        return p, None

    def test_allow_and_deny(self):
        import answers
        for answer in ("allow", "deny"):
            p, ask_id = self.ask()
            self.assertTrue(answers.reply(ask_id, answer))
            out, err = p.communicate(timeout=10)
            d = json.loads(out)["hookSpecificOutput"]
            self.assertEqual((d["hookEventName"], d["decision"]["behavior"], err), ("PermissionRequest", answer, b""))
            self.assertEqual(os.listdir(self.asks), [])

    def test_answered_in_the_terminal(self):
        import answers
        p, ask_id = self.ask()
        os.unlink(os.path.join(self.asks, ask_id + ".json"))   # what answers.current() does
        self.assertEqual(p.communicate(timeout=10), (b"", b""))
        self.assertFalse(answers.reply(ask_id, "allow"))

    def test_decides_nothing_when_off_or_closed(self):
        self.switch(False)
        p, ask_id = self.ask()
        self.assertIsNone(ask_id)
        self.assertEqual((p.communicate(timeout=10), p.returncode), ((b"", b""), 0))
        self.switch(True)
        os.unlink(os.path.join(self.folder, "app.lock"))
        p, ask_id = self.ask()
        self.assertIsNone(ask_id)

    def test_bad_replies(self):
        import answers
        for args in (("../../x", "allow"), ("a" * 32, "allow"), ("a" * 32, "always")):
            self.assertFalse(answers.reply(*args))

    def test_only_what_can_be_read_whole(self):
        import answers
        q = answers.question
        self.assertEqual(q("Bash", {"command": "make\nmake install"}), "make\nmake install")
        self.assertEqual(q("PowerShell", {"command": "Get-ChildItem"}), "Get-ChildItem")
        self.assertIsNone(q("Bash", {"command": "x" * 501}))
        self.assertIsNone(q("Bash", {"command": "\n".join("abcdefghijklmnop")}))
        self.assertIsNone(q("Bash", {"command": "rm \u202egpj.x"}))    # hides what it does
        self.assertIsNone(q("Bash", {"command": "ls", "dangerouslyDisableSandbox": True}))
        self.assertIsNone(q("Edit", {"file_path": "C:/x"}))
        self.assertIsNone(q("Bash", {}))

    def test_current(self):
        import answers
        os.makedirs(answers.ask_dir(), exist_ok=True)
        for ask_id, session in (("a" * 32, "s"), ("b" * 32, "gone")):
            answers.write(answers.path_of(ask_id, ".json"),
                          json.dumps({"session": session, "tool": "Bash", "text": "ls", "ts": NOW}))
        views = {"s": {"mode": "waiting"}, "gone": {"mode": "thinking"}}
        shown = answers.current({"session": "s"}, views, NOW + 1)
        self.assertEqual(shown, {"id": "a" * 32, "tool": "Bash", "text": "ls"})
        self.assertTrue(os.path.exists(answers.path_of("b" * 32, ".json")))    # its state may be on its way
        answers.current({"session": "s"}, views, NOW + 5)
        self.assertFalse(os.path.exists(answers.path_of("b" * 32, ".json")))

    def test_answer_hook_in_settings(self):
        path = os.path.join(self.dir, "settings.json")
        mine = {"hooks": {"PermissionRequest": [{"hooks": [{"type": "command", "command": "mine"}]}]}}
        with open(path, "w") as f:
            json.dump(mine, f)

        def commands():
            with open(path) as f:
                return [h for e in json.load(f)["hooks"].get("PermissionRequest", []) for h in e["hooks"]]

        with contextlib.redirect_stdout(io.StringIO()):
            install.install_settings(path)
            install.set_answer(True, path)
            install.set_answer(True, path)
            install.install_settings(path)   # an update keeps it on
            ours = [h for h in commands() if "claudito_answer" in h["command"]]
            self.assertEqual([(h.get("async"), h["timeout"]) for h in ours], [(None, 600)])
            self.assertTrue(install.answer_enabled(path))
            install.set_answer(False, path)
            self.assertFalse([h for h in commands() if "claudito_answer" in h["command"]])
            self.assertFalse(os.path.exists(os.path.join(self.folder, "answer.on")))
            self.assertIn("mine", [h["command"] for h in commands()])
            install.set_answer(True, path)
            install.uninstall_settings(path)
            with open(path) as f:
                self.assertEqual(json.load(f), mine)


if __name__ == "__main__":
    unittest.main()
