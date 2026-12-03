"""The plan limit closest to running out, from what Claude Code's status line
last reported (claudito-statusline), for the battery over Claudito's head."""
import json

KEYS = ("five_hour", "seven_day")


def rows(statusline, now):
    """[(percent, when it resets or None)]. Windows that have reset since the
    report count as 0."""
    limits = (statusline or {}).get("rate_limits") if isinstance(statusline, dict) else None
    out = []
    for key in KEYS:
        lim = (limits or {}).get(key) if isinstance(limits, dict) else None
        if not isinstance(lim, dict):
            continue
        pct, at = lim.get("used_percentage"), lim.get("resets_at")
        if not isinstance(pct, (int, float)) or isinstance(pct, bool):
            continue
        if not isinstance(at, (int, float)) or isinstance(at, bool):
            at = None
        elif at <= now:
            pct, at = 0, None
        out.append((max(0.0, min(100.0, float(pct))), at))
    return out


def closest(limit_rows):
    """{"pct", "resetsAt"} of the limit closest to running out, or {}."""
    if not limit_rows:
        return {}
    pct, at = max(limit_rows, key=lambda r: (r[0], r[1] or 0))
    return {"pct": pct, "resetsAt": at or 0}


def read(path, now):
    try:
        with open(path, encoding="utf-8") as f:
            return closest(rows(json.load(f), now))
    except (OSError, ValueError):
        return {}
