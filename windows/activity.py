"""Works out what Claudito should show from what is on disk.

Two sources:
  - state.json, written by the hook: the last event of every session
  - <claude config>/sessions/<pid>.json, kept by Claude Code itself: whether
    each running session is busy, waiting or idle right now. No hook fires when
    you answer a permission prompt, press Esc or close the terminal, and this
    file is the only trace of that. It is internal to Claude Code and may
    change or go away, so everything here also works without it.
"""
import json
import os
import re

TOOL_MODES = {"build", "terminal", "search", "explore", "lead", "plan", "create", "work"}
BUSY_MODES = TOOL_MODES | {"thinking", "oops", "compact"}

DONE_SECONDS = 6
WAKE_SECONDS = 3
OOPS_SECONDS = 3
IDLE_SECONDS = 600        # then it falls asleep
LOST_TOOL_SECONDS = 900   # a tool that never reported back
LOST_WAIT_SECONDS = 1800  # a request nobody answered, with no session file to ask
GONE_SECONDS = 5          # missing from the registry this long: it was closed
SETTLE_SECONDS = 1.5      # a session turns idle just before its Stop event lands
HAT_GAP_SECONDS = 1.5     # short "thinking" gaps between tools keep the hat on
AGENT_SECONDS = 900       # a subagent nobody heard from in this long is gone
CROWD = 3                 # sessions shown beside the main one, at most

# Which session is shown when there are several; the latest wins a tie.
RANK = {"waiting": 4, "done": 3, "wake": 1, "idle": 1, "sleep": 0}
BUSY_RANK = 2

# Sessions of the Claude desktop app, which has its own notifications for
# permissions. It has none for these tools, which also wait for you.
DESKTOP = {"claude-desktop", "claude-desktop-3p"}
QUESTIONS = {"AskUserQuestion", "ExitPlanMode"}

ASLEEP = {"mode": "sleep", "tool": "", "detail": "", "project": "", "ts": 0, "session": "", "turn": 0,
          "desktop": False, "pid": 0, "resume": "", "agents": [], "stats": {},
          "tasks": {}}


def sessions_dir():
    config = os.environ.get("CLAUDE_CONFIG_DIR") or os.path.join(os.path.expanduser("~"), ".claude")
    return os.path.join(config, "sessions")


def sessions_dirs():
    """Every folder where a Claude Code keeps its running sessions: the usual
    one (the terminal, and the desktop app's Code tab, which shares it), and
    a CLAUDE_CONFIG_DIR of its own if one is set apart."""
    home = os.path.join(os.path.expanduser("~"), ".claude", "sessions")
    out = []
    for d in (sessions_dir(), home):
        if d not in out and os.path.isdir(d):
            out.append(d)
    return out


def _number(v):
    return v if isinstance(v, (int, float)) and not isinstance(v, bool) else 0


def read_registry(folder=None, alive=None):
    """{session id: {"status", "since", "desktop", "pid", "project", "name"}} of the
    sessions running now, or None if this Claude Code doesn't keep them."""
    if folder is None:
        folders = sessions_dirs()
        if not folders:
            return None
        out = {}
        for d in folders:
            for sid, s in (read_registry(d, alive) or {}).items():
                if sid not in out or s["since"] >= out[sid]["since"]:
                    out[sid] = s
        return out
    alive = alive or process_alive
    try:
        names = os.listdir(folder)
    except OSError:
        return None
    out = {}
    for name in names:
        stem, ext = os.path.splitext(name)
        if ext != ".json" or not stem.isdigit():
            continue
        try:
            with open(os.path.join(folder, name), encoding="utf-8") as f:
                d = json.load(f)
        except (OSError, ValueError):
            continue
        if not isinstance(d, dict) or not isinstance(d.get("sessionId"), str):
            continue
        if not alive(int(stem), d.get("procStart")):
            continue
        since = _number(d.get("statusUpdatedAt")) / 1000
        old = out.get(d["sessionId"])
        if not old or since >= old["since"]:
            cwd = d.get("cwd") if isinstance(d.get("cwd"), str) else ""
            out[d["sessionId"]] = {"status": d.get("status"), "since": since,
                                   "desktop": d.get("entrypoint") in DESKTOP, "pid": int(stem),
                                   "project": _project(cwd),
                                   "name": d.get("name") if isinstance(d.get("name"), str) else ""}
    return out


# Folder of a conversation of the desktop app that isn't in a project:
# ...\Claude-Data\<app>\scratch-workspaces\<id>\<id>\scratch-2026-12-14-4d58fa
SCRATCH = re.compile(r"scratch-\d{4}-\d{2}-\d{2}-[0-9a-f]+", re.I)
SCRATCH_NAME = "Claude"


def is_scratch(project):
    return bool(SCRATCH.fullmatch(project or ""))


def project_label(project, live):
    """What to call a session's project: the session's own name, for a desktop
    app conversation in a scratch folder (whose name means nothing)."""
    if not is_scratch(project):
        return project
    return ((live or {}).get("name") or "").strip()[:48] or SCRATCH_NAME


def _project(cwd):
    """The folder's name, or its repository's if it is a git worktree (the
    desktop app's Code tab runs each session in one)."""
    cwd = cwd.rstrip("\\/")
    if not cwd:
        return ""
    from compat import main_repo
    return os.path.basename(main_repo(cwd) or cwd)


# What a session's status in the registry means, for one the hook hasn't told about.
REGISTRY_MODES = {"busy": "thinking", "waiting": "waiting", "idle": "idle"}


def from_registry(live):
    """A state.json-like entry for a running session the hook knows nothing of:
    one started before Claudito's hooks were installed, or by a Claude Code
    that doesn't run them. It shows what Claude Code itself says it's doing."""
    mode = REGISTRY_MODES.get(live.get("status"), "idle")
    return {"mode": mode, "tool": "", "detail": "", "project": live.get("project") or "",
            "ts": live.get("since") or 0, "turn": live.get("since") if mode == "thinking" else 0,
            "registry": True}


def process_alive(pid, started=None):
    """Is it running, and is it the same process (Windows reuses pids)?
    Says yes when it can't tell."""
    if os.name != "nt":
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            return False
        except OSError:
            pass
        return True
    import ctypes
    from ctypes import wintypes
    k = ctypes.WinDLL("kernel32", use_last_error=True)
    k.OpenProcess.restype = wintypes.HANDLE
    k.OpenProcess.argtypes = (wintypes.DWORD, wintypes.BOOL, wintypes.DWORD)
    k.CloseHandle.argtypes = (wintypes.HANDLE,)
    k.GetExitCodeProcess.argtypes = (wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD))
    k.GetProcessTimes.argtypes = (wintypes.HANDLE,) + (ctypes.POINTER(wintypes.FILETIME),) * 4
    handle = k.OpenProcess(0x1000, False, pid)   # PROCESS_QUERY_LIMITED_INFORMATION
    if not handle:
        return ctypes.get_last_error() != 87     # 87: there is no such pid
    try:
        code = wintypes.DWORD()
        if k.GetExitCodeProcess(handle, ctypes.byref(code)) and code.value != 259:   # STILL_ACTIVE
            return False
        times = [wintypes.FILETIME() for _ in range(4)]
        if str(started or "").isdigit() and k.GetProcessTimes(handle, *map(ctypes.byref, times)):
            created = (times[0].dwHighDateTime << 32) | times[0].dwLowDateTime
            return abs(created - int(started)) < 20_000_000   # 2 s, in 100 ns units
        return True
    finally:
        k.CloseHandle(handle)


def session_mode(s, now, live=None, gone=False):
    """What one session is doing. `live` is its registry entry, if any; `gone`
    means it was in the registry and no longer is."""
    if gone:
        return "sleep"
    raw = s.get("mode") or "idle"
    ts = _number(s.get("ts"))
    age = now - ts
    status = (live or {}).get("status")
    moved_on = bool(live) and live["since"] > ts   # Claude Code changed state after the last event
    stopped = moved_on and status == "idle" and now - live["since"] >= SETTLE_SECONDS   # and no Stop came

    if raw == "waiting":
        if moved_on and status == "busy":     # you said yes
            return s.get("resume") or "thinking"
        if stopped:                           # you said no, or pressed Esc
            return _resting(now - live["since"])
        if status != "waiting" and age > LOST_WAIT_SECONDS:
            return "sleep"
        return "waiting"
    if raw in BUSY_MODES and stopped:         # Esc: no Stop event
        return _resting(now - live["since"])
    if raw in ("idle", "done", "wake", "sleep") and moved_on and status == "busy":
        return "thinking"                     # at work again, though no hook said so
    if raw in ("idle", "done", "wake", "sleep") and moved_on and status == "waiting":
        return "waiting"
    if raw == "done":
        return "done" if age < DONE_SECONDS else _resting(age)
    if raw == "wake":
        return "wake" if age < WAKE_SECONDS else _resting(age)
    if raw == "sleep":
        return "sleep"
    if raw == "idle":
        return _resting(age)
    if age > LOST_TOOL_SECONDS and status != "busy":
        return "sleep"
    if raw == "oops":
        return "oops" if age < OOPS_SECONDS else "thinking"
    return raw


def agents_of(s, now, mode):
    """[{"id", "mode", "detail", "type"}] of the subagents of a session at work, oldest first."""
    agents = s.get("agents")
    if mode == "sleep" or not isinstance(agents, dict):
        return []
    out = []
    for aid, a in agents.items():
        if not isinstance(a, dict) or now - _number(a.get("ts")) >= AGENT_SECONDS:
            continue
        out.append({"id": str(aid), "mode": str(a.get("mode") or "thinking"), "detail": str(a.get("detail") or ""),
                    "type": str(a.get("type") or ""), "ts": _number(a.get("ts"))})
    out.sort(key=lambda a: a["ts"])
    return out


def stats_of(s):
    """What the last turn did: {"add", "del", "files", "cmds", "errs"}, all numbers."""
    st = s.get("stats")
    if not isinstance(st, dict):
        return {}
    files = st.get("files")
    out = {"add": _number(st.get("add")), "del": _number(st.get("del")),
           "files": len(files) if isinstance(files, list) else 0,
           "cmds": _number(st.get("cmds")), "errs": _number(st.get("errs"))}
    return out if any(out.values()) else {}


def tasks_of(s):
    """{"done", "total"} of the session's to-do list, or {} without one."""
    tasks = s.get("tasks")
    if not isinstance(tasks, dict) or not tasks:
        return {}
    return {"done": sum(1 for v in tasks.values() if v == "completed"), "total": len(tasks)}


def crowd(views, shown, limit=CROWD):
    """The other sessions worth showing beside `shown`: awake, most urgent first."""
    others = [v for sid, v in views.items() if sid != shown.get("session") and v["mode"] != "sleep"]
    others.sort(key=lambda v: (RANK.get(v["mode"], BUSY_RANK), v["ts"]), reverse=True)
    return others[:limit], max(0, len(others) - limit)


def _resting(age):
    return "idle" if age < IDLE_SECONDS else "sleep"


class Tracker:
    """Follows every session and picks the one to show."""

    def __init__(self):
        self.seen = {}   # session -> when it was last in the registry
        self.shown = dict(ASLEEP)

    def update(self, state_text, registry, now):
        """Returns (what to show, {session id: the same for each session}).
        The second is None if state.json could not be read this time."""
        try:
            sessions = json.loads(state_text).get("sessions") if state_text else {}
        except (ValueError, AttributeError):
            return self.shown, None   # half-written: try again on the next poll
        if not isinstance(sessions, dict):
            sessions = {}
        for sid in registry or ():
            self.seen[sid] = now
        # Running sessions the hook never told about still count.
        sessions = dict(sessions)
        for sid, live in (registry or {}).items():
            if sid not in sessions:
                sessions[sid] = from_registry(live)

        views = {}
        for sid, s in sessions.items():
            if not isinstance(s, dict):
                continue
            live = (registry or {}).get(sid)
            # Not at the first miss: its file may be half-written right now.
            gone = registry is not None and sid in self.seen and now - self.seen[sid] > GONE_SECONDS
            mode = session_mode(s, now, live, gone)
            views[sid] = {
                "mode": mode,
                "tool": str(s.get("tool") or ""),
                "detail": str(s.get("detail") or ""),
                "project": project_label(str(s.get("project") or ""), live),
                "ts": _number(s.get("ts")),
                "turn": _number(s.get("turn")),
                "session": sid,
                "desktop": bool((live or {}).get("desktop")),
                "pid": (live or {}).get("pid") or 0,
                "resume": str(s.get("resume") or ""),
                "agents": agents_of(s, now, mode),
                "stats": stats_of(s),
                "tasks": tasks_of(s),
            }
        best = max(views.values(), key=lambda v: (RANK.get(v["mode"], BUSY_RANK), v["ts"]),
                   default=dict(ASLEEP))
        old = self.shown
        if (best["mode"] == "thinking" and old["mode"] in TOOL_MODES
                and old["session"] == best["session"] and now - best["ts"] < HAT_GAP_SECONDS):
            best = {**best, "mode": old["mode"], "tool": old["tool"], "detail": old["detail"]}
        self.shown = best
        return best, views


class Notifier:
    """Decides when something deserves a Windows notification."""

    WAIT_DELAY = 5       # don't bother you about what you answer right away
    LONG_TASK = 60

    def __init__(self, now):
        self.started = now
        self.waiting = {}    # session -> [event ts, waiting since, told]
        self.done = {}       # session -> ts of the last "done" already handled

    def update(self, views, now):
        """[("waiting" | "done", view, seconds)] to tell the user about now."""
        out = []
        for sid, v in views.items():
            if v["mode"] == "waiting":
                w = self.waiting.get(sid)
                if not w or w[0] != v["ts"]:
                    # Older than this app: you already know, or it is stale.
                    w = self.waiting[sid] = [v["ts"], now, v["ts"] < self.started]
                if not w[2] and now - w[1] >= self.WAIT_DELAY:
                    w[2] = True
                    permission = v["tool"] and v["tool"] not in QUESTIONS
                    if not (permission and v.get("desktop")):   # the app tells you itself
                        out.append(("waiting", v, now - v["ts"]))
            else:
                self.waiting.pop(sid, None)
            if v["mode"] == "done" and self.done.get(sid) != v["ts"]:
                self.done[sid] = v["ts"]
                took = v["ts"] - v["turn"] if v["turn"] else 0
                if v["ts"] >= self.started and took >= self.LONG_TASK:
                    out.append(("done", v, took))
        return out


class Chimes:
    """Decides when to play a sound: as soon as a session starts waiting for
    you, and when a task of at least a few seconds ends."""

    MIN_TASK = 10

    def __init__(self, now):
        self.started = now
        self.heard = {}   # session -> (mode, event ts) already played

    def update(self, views, now):
        out = []
        for sid, v in views.items():
            key = (v["mode"], v["ts"])
            if v["mode"] not in ("waiting", "done"):
                self.heard.pop(sid, None)
                continue
            if self.heard.get(sid) == key:
                continue
            self.heard[sid] = key
            if v["ts"] < self.started:
                continue
            if v["mode"] == "waiting":
                out.append("waiting")
            elif v["turn"] and v["ts"] - v["turn"] >= self.MIN_TASK:
                out.append("done")
        return sorted(set(out), reverse=True)   # "waiting" first
