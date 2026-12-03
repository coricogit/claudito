"""The processes above a Claude Code session, and bringing the window of one
of them to the front in KWin (KDE Plasma 6), so clicking a Claudito or a
notification takes you to its terminal (or app).

    claudito-focus <pid> [<pid> ...]   the session's process, then its parents
"""
import json
import os
import subprocess
import tempfile

MAX_DEPTH = 16


def parent_of(pid):
    try:
        with open(f"/proc/{pid}/stat", "rb") as f:
            stat = f.read()
    except OSError:
        return 0
    fields = stat.rpartition(b")")[2].split()   # after the name: state, ppid, ...
    try:
        return int(fields[1])
    except (IndexError, ValueError):
        return 0


def ancestors(pid, parent=parent_of, depth=MAX_DEPTH):
    """[pid, its parent, its grandparent, ...] up to (not including) init."""
    out = []
    while isinstance(pid, int) and pid > 1 and pid not in out and len(out) < depth:
        out.append(pid)
        pid = parent(pid)
    return out


# The first pid of the list that owns a normal window wins; of several windows,
# the one highest in the stacking order (the one you were in last). Windows are
# picked by pid, never by class or title.
KWIN_SCRIPT = """
const pids = %s;
const all = workspace.windowList();
const order = workspace.stackingOrder;
let target = null;
for (const pid of pids) {
  const mine = all.filter(w => w.pid === pid && w.normalWindow && !w.skipTaskbar);
  if (mine.length) {
    mine.sort((a, b) => order.indexOf(b) - order.indexOf(a));
    target = mine[0];
    break;
  }
}
if (target) {
  if (target.minimized) target.minimized = false;
  workspace.activeWindow = target;
}
"""


def clean_pids(pids):
    out = []
    for p in pids[:MAX_DEPTH]:
        try:
            n = int(p)
        except (TypeError, ValueError):
            continue
        if n > 1 and n not in out:
            out.append(n)
    return out


def busctl(*args):
    return subprocess.run(["busctl", "--user", *args], stdin=subprocess.DEVNULL,
                          capture_output=True, text=True, timeout=5)


def focus(pids):
    """Asks KWin to activate the window of the first of pids that has one.
    True if KWin ran the script (not whether a window was found)."""
    pids = clean_pids(pids)
    if not pids:
        return False
    runtime = os.environ.get("XDG_RUNTIME_DIR") or f"/run/user/{os.getuid()}"
    folder = os.path.join(runtime, "claudito")
    os.makedirs(folder, mode=0o700, exist_ok=True)
    fd, path = tempfile.mkstemp(dir=folder, prefix=".focus-", suffix=".js")
    name = "claudito-focus-" + os.path.basename(path)[7:-3]
    try:
        with os.fdopen(fd, "w") as f:
            f.write(KWIN_SCRIPT % json.dumps(pids))
        r = busctl("call", "org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting",
                   "loadScript", "ss", path, name)
        parts = r.stdout.split()
        if r.returncode != 0 or len(parts) != 2 or not parts[1].lstrip("-").isdigit() or int(parts[1]) < 0:
            return False
        ok = busctl("call", "org.kde.KWin", f"/Scripting/Script{int(parts[1])}",
                    "org.kde.kwin.Script", "run").returncode == 0
        busctl("call", "org.kde.KWin", "/Scripting", "org.kde.kwin.Scripting", "unloadScript", "s", name)
        return ok
    except (OSError, subprocess.SubprocessError):
        return False
    finally:
        try:
            os.unlink(path)
        except OSError:
            pass
