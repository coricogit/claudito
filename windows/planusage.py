"""The plan limits straight from Anthropic, for when no status line reports them.

Claude Code's status line (claudito-statusline) passes the 5-hour and weekly
limits along, but only in the terminal: the Code tab of the Claude desktop app
never runs it. Then Claudito asks the same place Claude Code's /usage does,
with the sign-in Claude Code keeps in ~/.claude/.credentials.json.

Careful with that sign-in: Claudito only reads it. It never refreshes an
expired token (that would rotate the refresh token from under Claude Code and
sign it out); it waits for Claude Code to do it.
"""
import datetime as dt
import json
import os
import re
import time

URL = "https://api.anthropic.com/api/oauth/usage"
STALE = 300        # the status line this old: ask Anthropic instead
EVERY = 300        # ask at most this often
AFTER_ERROR = 900  # and wait this long after a failure
KEYS = ("five_hour", "seven_day")
PROBLEM_AFTER = 3  # failures in a row before Claudito says why the limits are old


def failure_kind(error):
    """Why asking failed, in words Claudito can explain:
    "signin" (the sign-in was refused), "server" (Anthropic answered with an
    error), "answer" (an answer that isn't what was expected) or "offline"."""
    import urllib.error
    if isinstance(error, urllib.error.HTTPError):
        return "signin" if error.code in (401, 403) else "server"
    if isinstance(error, (ValueError, LookupError, TypeError)):
        return "answer"
    return "offline"


def credentials_path():
    config = os.environ.get("CLAUDE_CONFIG_DIR") or os.path.join(os.path.expanduser("~"), ".claude")
    return os.path.join(config, ".credentials.json")


def token(now, path=None):
    """Claude Code's access token, if there is one and it hasn't expired."""
    try:
        with open(path or credentials_path(), encoding="utf-8") as f:
            oauth = json.load(f).get("claudeAiOauth") or {}
    except (OSError, ValueError, AttributeError):
        return None
    tok, expires = oauth.get("accessToken"), oauth.get("expiresAt")
    if not isinstance(tok, str) or not tok:
        return None
    if isinstance(expires, (int, float)) and expires / 1000 <= now + 60:
        return None
    return tok


def _when(text):
    # Before 3.11 fromisoformat() wants 0, 3 or 6 digits of a second, and
    # Anthropic sends any number ("09:49:59.5+00:00").
    text = re.sub(r"(\.\d+)", lambda m: (m.group(1) + "000000")[:7], str(text).replace("Z", "+00:00"), count=1)
    try:
        return dt.datetime.fromisoformat(text).timestamp()
    except ValueError:
        return None


def parse(data):
    """{"five_hour": {"percent", "resetsAt"}, "seven_day": ...} from the answer."""
    out = {}
    if not isinstance(data, dict):
        return out
    for key in KEYS:
        lim = data.get(key)
        if not isinstance(lim, dict):
            continue
        pct = lim.get("utilization")
        if not isinstance(pct, (int, float)) or isinstance(pct, bool):
            continue
        out[key] = {"percent": pct, "resetsAt": _when(lim.get("resets_at")) if lim.get("resets_at") else None}
    return out


def _ask(tok, timeout=10):
    import urllib.request
    req = urllib.request.Request(URL, headers={
        "Authorization": "Bearer " + tok, "anthropic-beta": "oauth-2025-04-20",
        "Content-Type": "application/json", "User-Agent": "claudito"})
    with urllib.request.urlopen(req, timeout=timeout) as r:
        return json.load(r)


class PlanUsage:
    """Asks Anthropic now and then and remembers the answer on disk, so that a
    restart doesn't ask again straight away."""

    def __init__(self, cache_path, ask=_ask, token_of=token):
        self.path = cache_path
        self.ask, self.token_of = ask, token_of
        try:
            with open(cache_path, encoding="utf-8") as f:
                self.cache = json.load(f)
            if not isinstance(self.cache, dict):
                raise ValueError
        except (OSError, ValueError):
            self.cache = {}

    def _save(self):
        try:
            tmp = self.path + ".tmp"
            with open(tmp, "w", encoding="utf-8") as f:
                json.dump(self.cache, f)
            os.replace(tmp, self.path)
        except OSError:
            pass

    def latest(self, now):
        """(limits, when they were read), asking again if it's time; ({}, None)
        if Anthropic was never asked successfully."""
        tried = self.cache.get("tried") or 0
        wait = AFTER_ERROR if self.cache.get("failed") else EVERY
        if now - tried >= wait:
            tok = self.token_of(now)
            if tok:
                self.cache["tried"] = now
                try:
                    lims = parse(self.ask(tok))   # empty for plans without these limits
                    self.cache.update(failed=False, limits=lims, at=now, failures=0)
                    self.cache.pop("problem", None)
                except Exception as e:
                    failures = self.cache.get("failures")
                    failures = failures + 1 if isinstance(failures, int) else 1
                    problem = self.cache.get("problem") if isinstance(self.cache.get("problem"), dict) else {}
                    self.cache.update(failed=True, failures=failures, problem={
                        "kind": failure_kind(e), "since": problem.get("since") or now})
                self._save()
        lims = self.cache.get("limits")
        return (lims, self.cache.get("at")) if isinstance(lims, dict) and lims else ({}, None)

    def problem(self):
        """{"kind", "since", "failures"} once asking has failed PROBLEM_AFTER
        times in a row, else None. "since" is when the first of them failed."""
        failures, problem = self.cache.get("failures"), self.cache.get("problem")
        if not isinstance(failures, int) or failures < PROBLEM_AFTER or not isinstance(problem, dict):
            return None
        return {"kind": problem.get("kind") or "offline", "since": problem.get("since"), "failures": failures}


def merge(live, fetched, at, now):
    """claudito-usage's "live" with the limits from Anthropic when the status
    line's are missing or older. Adds "limitsUpdated" (when the limits shown
    were read); "updated" stays the status line's, or None without one."""
    live = dict(live) if isinstance(live, dict) else None
    saved = (live or {}).get("updated")
    saved = saved if isinstance(saved, (int, float)) else None
    has_own = bool((live or {}).get("limits"))
    if fetched and at and (not has_own or saved is None or (now - saved > STALE and at > saved)):
        live = live or {"updated": None}
        live["limits"] = {k: dict(v) for k, v in fetched.items()}
        live["limitsUpdated"] = at
        live["limitsFrom"] = "anthropic"
    elif live is not None:
        live["limitsUpdated"] = saved
    return live
