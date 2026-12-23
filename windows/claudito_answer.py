"""Claude Code hook that lets you answer permission requests from Claudito.

    claudito_answer.py      the PermissionRequest hook (event on stdin)

Claude Code asks in the terminal at the same time, and whoever answers first
wins. It waits for Claudito's buttons and prints the decision; it prints
nothing, and so decides nothing, if the option is off, the request can't be
shown whole, you answered in the terminal, Claudito isn't running or
something fails.
"""
import sys

sys.dont_write_bytecode = True

import json  # noqa: E402
import os  # noqa: E402
import time  # noqa: E402
import uuid  # noqa: E402

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

WAIT_SECONDS = 580   # under the hook's own timeout (install.py sets 600)
POLL_SECONDS = 0.15
ALIVE_SECONDS = 3    # how often to look again that Claudito is still open


def decision(answer):
    d = {"behavior": "allow"} if answer == "allow" else \
        {"behavior": "deny", "message": "The user denied this from Claudito."}
    return {"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": d}}


def hook():
    import compat
    compat.setup_env()
    compat.utf8_stdio()
    import answers

    parent = os.getppid()
    ev = json.load(sys.stdin)
    if not isinstance(ev, dict) or ev.get("hook_event_name") != "PermissionRequest" or not answers.enabled():
        return
    tool = str(ev.get("tool_name") or "")
    text = answers.question(tool, ev.get("tool_input"))
    if text is None or not answers.claudito_running():   # nobody to show it
        return
    os.makedirs(answers.ask_dir(), exist_ok=True)
    ask_id = uuid.uuid4().hex
    try:
        answers.write(answers.path_of(ask_id, ".json"), json.dumps(
            {"session": str(ev.get("session_id") or "default"), "tool": tool, "text": text, "ts": time.time()}))
        end = time.monotonic() + WAIT_SECONDS
        checked = time.monotonic()
        while time.monotonic() < end and os.getppid() == parent:
            try:
                with open(answers.path_of(ask_id, ".answer"), encoding="utf-8") as f:
                    answer = f.read()
            except OSError:
                answer = ""
            if answer in ("allow", "deny"):
                print(json.dumps(decision(answer)), flush=True)
                return
            if not os.path.exists(answers.path_of(ask_id, ".json")):
                return   # settled in the terminal
            if time.monotonic() - checked > ALIVE_SECONDS:
                checked = time.monotonic()
                if not answers.claudito_running():
                    return   # Claudito went away
            time.sleep(POLL_SECONDS)
    finally:
        answers.drop(ask_id)


if __name__ == "__main__":
    try:
        hook()
    except (Exception, KeyboardInterrupt):   # never break Claude Code: the terminal still asks
        pass
    sys.exit(0)
