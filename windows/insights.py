"""What Claudito works out from what it has seen: when the 5-hour limit will
run out at the current pace, and what Claude Code did today.

Pure functions over plain lists and dicts, so they can be tested without
files; claudito-usage and claudito-watch keep the data on disk.
"""
import datetime as dt

# ---------- Limit forecast ----------

HISTORY_SECONDS = 6 * 3600    # samples older than this are dropped
PACE_SECONDS = 30 * 60        # the pace is measured over the last half hour
MIN_SPAN_SECONDS = 5 * 60     # and needs at least this much of it
SAME_WINDOW_SECONDS = 120     # resetsAt jitters a little between reports


def record(samples, now, pct, resets):
    """samples with [now, pct, resets] added, old ones and repeats dropped."""
    if not isinstance(pct, (int, float)):
        return samples
    kept = [s for s in samples if isinstance(s, list) and len(s) == 3
            and isinstance(s[0], (int, float)) and now - s[0] <= HISTORY_SECONDS]
    if kept and kept[-1][1] == pct and now - kept[-1][0] < 60:
        return kept
    kept.append([now, pct, resets])
    return kept


def forecast(samples, now, pct, resets):
    """When pct reaches 100 at the pace of the last half hour, as
    {"at", "beforeReset", "perHour"}; None if it isn't climbing, or there is
    too little to go on."""
    if not isinstance(pct, (int, float)) or pct >= 100:
        return None

    def same_window(r):
        if resets is None or r is None:
            return resets is None and r is None
        return abs(r - resets) <= SAME_WINDOW_SECONDS

    window = [s for s in samples if now - s[0] <= PACE_SECONDS and same_window(s[2])]
    if not window:
        return None
    t0, p0 = window[0][0], window[0][1]
    span = now - t0
    if span < MIN_SPAN_SECONDS or pct <= p0:
        return None
    per_second = (pct - p0) / span
    at = now + (100 - pct) / per_second
    return {
        "at": at,
        "beforeReset": resets is not None and at < resets,
        "perHour": round(per_second * 3600, 1),
    }


# ---------- Warning before the limit ----------

WARN_AHEAD_SECONDS = 45 * 60   # warn when the pace reaches 100 % this soon, before the reset
WARN_PERCENT = 90              # or once this much is used, whatever the pace


def limit_warning(samples, now, pct, resets, warned):
    """{"pct", "at", "resetsAt"} to warn about the 5-hour limit now, or None.
    Once per window: warned is the resetsAt of the last window warned about.
    "at" is when the pace reaches 100 %, or None when it's the 90 % that warns."""
    if not isinstance(pct, (int, float)) or pct >= 100 or not isinstance(resets, (int, float)):
        return None
    if isinstance(warned, (int, float)) and abs(warned - resets) <= SAME_WINDOW_SECONDS:
        return None
    f = forecast(samples, now, pct, resets)
    soon = f is not None and f["beforeReset"] and f["at"] - now <= WARN_AHEAD_SECONDS
    if not soon and pct < WARN_PERCENT:
        return None
    return {"pct": pct, "at": f["at"] if soon else None, "resetsAt": resets}


# ---------- The week's pace ----------

WEEK_SECONDS = 7 * 86400
WEEK_AHEAD_POINTS = 10    # this far over the even pace warns
WEEK_WARN_PERCENT = 25    # but not before this much of the week is used


def week_pace(pct, resets, now):
    """Where the weekly limit stands against an even pace to its reset:
    {"expected", "ahead", "perDay", "daysLeft"}. expected is the percent used
    by now at an even pace, ahead how many points over it (negative under),
    perDay the percent a day left to spend until the reset. None without a
    reset to go by."""
    if not isinstance(pct, (int, float)) or not isinstance(resets, (int, float)) or resets <= now:
        return None
    left = min(WEEK_SECONDS, resets - now)
    expected = 100.0 * (1 - left / WEEK_SECONDS)
    days_left = left / 86400
    per_day = max(0.0, 100.0 - pct) / max(days_left, 1 / 24)
    return {"expected": round(expected, 1), "ahead": round(pct - expected, 1),
            "perDay": round(per_day, 1), "daysLeft": round(days_left, 2)}


def week_warning(pct, resets, now, warned):
    """{"pct", "ahead", "perDay", "resetsAt"} to warn that the week goes too
    fast, once per weekly window (warned: the resetsAt last warned about)."""
    p = week_pace(pct, resets, now)
    if p is None or pct >= 100 or pct < WEEK_WARN_PERCENT or p["ahead"] < WEEK_AHEAD_POINTS:
        return None
    if isinstance(warned, (int, float)) and abs(warned - resets) <= SAME_WINDOW_SECONDS:
        return None
    return {"pct": pct, "ahead": p["ahead"], "perDay": p["perDay"], "resetsAt": resets}


# ---------- Today's timeline ----------

# Modes worth a stretch on the timeline; "thinking" counts with the hat it
# keeps, and resting modes end a stretch.
WORK_MODES = {"build", "terminal", "search", "explore", "lead", "plan", "create", "work", "thinking"}
MERGE_SECONDS = 20       # a gap this short joins two stretches of the same mode
MAX_SPANS = 2000


def day_of(ts):
    return dt.datetime.fromtimestamp(ts).strftime("%Y-%m-%d")


def _session_of(span):
    return span[4] if len(span) == 5 else ""


def track(log, now, mode, project, session=""):
    """The day log after seeing one session in mode at now: {"date",
    "spans": [[start, end, mode, project, session], ...], "open": {session:
    True}}. Each session keeps its own stretch going, so sessions that run
    side by side all count. A new day starts a new log."""
    today = day_of(now)
    if not isinstance(log, dict) or log.get("date") != today:
        log = {"date": today, "spans": [], "open": {}}
    if not isinstance(log.get("open"), dict):
        log["open"] = {}   # a log from before sessions were told apart
    spans, is_open = log["spans"], log["open"]
    session = str(session or "")[:64]
    last = next((sp for sp in reversed(spans) if _session_of(sp) == session), None)
    if mode not in WORK_MODES:
        is_open.pop(session, None)
        return log
    if mode == "thinking" and last and is_open.get(session):
        last[1] = now   # thinking between tools keeps the last hat
        return log
    project = str(project or "")[:60]
    if last and last[2] == mode and last[3] == project and (is_open.get(session) or now - last[1] <= MERGE_SECONDS):
        last[1] = now
    else:
        if last and is_open.get(session):
            last[1] = now
        spans.append([now, now, mode, project, session])
        del spans[:-MAX_SPANS]
    is_open[session] = True
    return log


def track_all(log, now, views):
    """track() for every session Claude Code has open; the ones that are gone
    stop their stretch."""
    views = views or {}
    for sid, v in views.items():
        log = track(log, now, v.get("mode"), v.get("project"), sid)
    if not views:
        log = track(log, now, "", "", "")
    for sid in [sid for sid in log["open"] if sid not in views]:
        log["open"].pop(sid, None)
    return log


def wall_seconds(spans):
    """Time with Claude at work, counting side-by-side sessions once."""
    total, end = 0, None
    for start, stop in sorted((sp["start"], sp["end"]) for sp in spans):
        if end is None or start > end:
            total += stop - start
            end = stop
        elif stop > end:
            total += stop - end
            end = stop
    return total


def summary(log, now):
    """Today's stretches and seconds per mode, for the usage card. A mode's
    seconds add up across sessions; "seconds" is wall time."""
    if not isinstance(log, dict) or log.get("date") != day_of(now):
        return {"spans": [], "totals": {}, "seconds": 0}
    spans, totals = [], {}
    for s in log.get("spans", []):
        if not (isinstance(s, list) and len(s) in (4, 5)):
            continue
        start, end, mode, project = s[:4]
        if not all(isinstance(v, (int, float)) for v in (start, end)) or mode not in WORK_MODES:
            continue
        end = max(end, start + 1)
        spans.append({"start": start, "end": end, "mode": mode, "project": str(project)[:60]})
        totals[mode] = totals.get(mode, 0) + (end - start)
    return {"spans": spans, "totals": totals, "seconds": wall_seconds(spans)}
