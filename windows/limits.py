"""The plan limits Claude Code's status line last reported, for the tray icon."""
import time

STRAINED = 80   # percent from which Claudito looks worried
LABELS = (("five_hour", "5 h"), ("seven_day", "7 d"))
TOOLTIP_MAX = 127   # Windows cuts tray tooltips here


def rows(usage, now=None):
    """[(label, percent, when it resets or None)] from claudito-usage's output.
    Windows that have reset since the report count as 0."""
    now = time.time() if now is None else now
    live = usage.get("live") if isinstance(usage, dict) else None
    limits = (live or {}).get("limits") or {}
    out = []
    for key, label in LABELS:
        lim = limits.get(key) or {}
        pct, at = lim.get("percent"), lim.get("resetsAt")
        if not isinstance(pct, (int, float)):
            continue
        if not isinstance(at, (int, float)):
            at = None
        elif at <= now:
            pct, at = 0, None
        out.append((label, pct, at))
    return out


def strained(limit_rows):
    return any(pct >= STRAINED for _, pct, _ in limit_rows)


def text(limit_rows, when):
    """One line; `when` writes a reset time."""
    return " · ".join(f"{label} {pct:.0f} %" + (f" ({when(at)})" if at else "") for label, pct, at in limit_rows)


def fit(lines, limit=TOOLTIP_MAX):
    """Joins the lines, shortening the first so that the rest is never cut."""
    rest = "".join("\n" + line for line in lines[1:])
    room = max(0, limit - len(rest))
    first = lines[0]
    if len(first) > room:
        first = first[:max(0, room - 1)] + "…"
    return (first + rest)[:limit]


def closest(limit_rows):
    """{"pct", "resetsAt"} of the limit closest to running out, or {}."""
    if not limit_rows:
        return {}
    _, pct, at = max(limit_rows, key=lambda r: (r[1], r[2] or 0))
    return {"pct": pct, "resetsAt": at}


def annotate(usage, samples, now):
    """Adds to claudito-usage's output what Omarchy's panel shows, and returns
    (usage, samples): the 5-hour window gets "forecast" (when the pace of the
    last half hour reaches 100 %, see insights.forecast), the weekly one
    "pace" (insights.week_pace). samples is the 5-hour history, kept by the
    caller between calls."""
    import insights
    live = usage.get("live") if isinstance(usage, dict) else None
    lims = live.get("limits") if isinstance(live, dict) else None
    if not isinstance(lims, dict):
        return usage, samples
    five, week = lims.get("five_hour"), lims.get("seven_day")
    if isinstance(five, dict) and isinstance(five.get("percent"), (int, float)):
        samples = insights.record(samples if isinstance(samples, list) else [], now,
                                  five["percent"], five.get("resetsAt"))
        five["forecast"] = insights.forecast(samples, now, five["percent"], five.get("resetsAt"))
    if isinstance(week, dict):
        week["pace"] = insights.week_pace(week.get("percent"), week.get("resetsAt"), now)
    return usage, samples


def running_out(usage, now):
    """The 5-hour forecast ({"at", "beforeReset"}) when, at the current pace, the
    window runs out before it resets; None otherwise. As the Omarchy bar shows it."""
    live = usage.get("live") if isinstance(usage, dict) else None
    five = ((live or {}).get("limits") or {}).get("five_hour") if isinstance(live, dict) else None
    f = five.get("forecast") if isinstance(five, dict) else None
    if not isinstance(f, dict) or f.get("beforeReset") is not True:
        return None
    at = f.get("at")
    return f if isinstance(at, (int, float)) and at > now else None


def warnings(usage, samples, now, warned_five, warned_week):
    """[(kind, notice)] to tell the user about now: "limit" before the 5-hour
    limit runs out, "week" when the week goes too fast. Each once per window:
    warned_* is the resetsAt last warned about."""
    import insights
    live = usage.get("live") if isinstance(usage, dict) else None
    lims = (live or {}).get("limits") or {}
    out = []
    five, week = lims.get("five_hour") or {}, lims.get("seven_day") or {}
    w = insights.limit_warning(samples or [], now, five.get("percent"), five.get("resetsAt"), warned_five)
    if w:
        out.append(("limit", w))
    w = insights.week_warning(week.get("percent"), week.get("resetsAt"), now, warned_week)
    if w:
        out.append(("week", w))
    return out
