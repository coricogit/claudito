"""Today's timeline from Claude Code's transcripts.

Claudito learns the day by watching Claude Code live (insights.track_all), so
on its own it only knows what happened while it was open. The transcripts
keep every message with its time and the tools it used: from them the day is
rebuilt as it really went, also before Claudito started or after a restart.

The time from one message to the next counts as work, in the mode of the tool
the first one used ("thinking" when it used none), unless the next one is
your own prompt (that was Claude waiting for you) or it came more than
GAP_SECONDS later.
"""
import datetime as dt
import glob
import json
import os

GAP_SECONDS = 300
MAX_SPANS = 2000
_cache = {}   # path -> (size, mtime, events): a transcript is read again only when it grows

SEARCH = {"Read", "Grep", "Glob", "LS", "LSP", "NotebookRead"}
BUILD = {"Edit", "Write", "MultiEdit", "NotebookEdit"}
TERMINAL = {"Bash", "PowerShell", "Monitor", "BashOutput", "KillShell", "TaskStop"}
EXPLORE = {"WebFetch", "WebSearch"}
LEAD = {"Agent", "Task", "Workflow", "SendMessage", "ListAgents"}
PLAN = {"TodoWrite", "TaskCreate", "TaskUpdate", "EnterPlanMode", "ExitPlanMode", "CronCreate", "ScheduleWakeup"}
CREATE = {"Artifact", "Skill"}


def mode_for_tool(tool):
    """The same groups as claudito-hook."""
    for mode, names in (("search", SEARCH), ("build", BUILD), ("terminal", TERMINAL), ("explore", EXPLORE),
                        ("lead", LEAD), ("plan", PLAN), ("create", CREATE)):
        if tool in names:
            return mode
    return "create" if tool.startswith("mcp__") else "work"


def _when(ev):
    try:
        return dt.datetime.fromisoformat(str(ev["timestamp"]).replace("Z", "+00:00")).timestamp()
    except (KeyError, ValueError):
        return None


def events(lines, project_of=lambda cwd: os.path.basename((cwd or "").rstrip("/\\"))):
    """[(ts, kind, mode, session, project)] of one transcript: kind is
    "assistant", "result" (a tool's answer) or "prompt" (you)."""
    out = []
    for line in lines:
        if '"timestamp"' not in line or ('"assistant"' not in line and '"user"' not in line):
            continue
        try:
            ev = json.loads(line)
        except ValueError:
            continue
        kind = ev.get("type")
        if kind not in ("assistant", "user") or ev.get("isSidechain"):
            continue
        ts = _when(ev)
        if ts is None:
            continue
        content = (ev.get("message") or {}).get("content")
        blocks = content if isinstance(content, list) else []
        if kind == "assistant":
            tools = [b.get("name", "") for b in blocks if isinstance(b, dict) and b.get("type") == "tool_use"]
            mode = mode_for_tool(tools[0]) if tools else "thinking"
            what = "assistant"
        else:
            result = any(isinstance(b, dict) and b.get("type") == "tool_result" for b in blocks)
            what, mode = ("result", "thinking") if result else ("prompt", "thinking")
        out.append((ts, what, mode, str(ev.get("sessionId") or "")[:64], str(project_of(ev.get("cwd")))[:60]))
    return out


def spans_of(evs, start, end):
    """[[start, end, mode, project, session]] between start and end."""
    spans = []
    evs = sorted(evs)
    for (t0, _, mode, sid, project), (t1, kind1, _, sid1, _) in zip(evs, evs[1:]):
        if sid1 != sid or kind1 == "prompt" or t1 - t0 > GAP_SECONDS or t1 <= start or t0 >= end:
            continue
        a, b = max(t0, start), min(t1, end)
        last = spans[-1] if spans else None
        if last and last[2] == mode and last[3] == project and last[4] == sid and a - last[1] <= 1:
            last[1] = b
        else:
            spans.append([a, b, mode, project, sid])
    return spans


def today(paths, now, project_of=None):
    """The day log insights.summary reads ({"date", "spans", "open"}), from
    the transcripts written today."""
    day = dt.datetime.fromtimestamp(now).date()
    start = dt.datetime.combine(day, dt.time()).timestamp()
    spans = []
    for path in paths:
        try:
            st = os.stat(path)
            if st.st_mtime < start:
                continue
            hit = _cache.get(path)
            if hit and hit[0] == st.st_size and hit[1] == st.st_mtime:
                evs = hit[2]
            else:
                with open(path, encoding="utf-8", errors="replace") as f:
                    evs = events(f, project_of) if project_of else events(f)
                _cache[path] = (st.st_size, st.st_mtime, evs)
        except OSError:
            continue
        by_session = {}
        for e in evs:
            by_session.setdefault(e[3], []).append(e)
        for evs in by_session.values():
            spans.extend(spans_of(evs, start, now))
    spans.sort()
    return {"date": day.isoformat(), "spans": spans[-MAX_SPANS:], "open": {}}


def transcript_paths(projects):
    return glob.glob(os.path.join(projects, "**", "*.jsonl"), recursive=True)
