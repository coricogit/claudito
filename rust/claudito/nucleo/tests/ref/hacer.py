"""Los casos de python.json, hechos con la versión de Python (../claudito): py -X utf8 claudito/nucleo/tests/ref/hacer.py
Todo en una carpeta temporal, sin tocar los datos de Claudito ni de Claude Code. Las horas son las de este equipo: en otra zona hay que volver a hacerlos."""
import copy, datetime as dt, hashlib, io, json, os, random, sys, tempfile

AQUI = os.path.dirname(os.path.abspath(__file__))
PY = os.path.join(os.path.abspath(os.path.join(AQUI, *[".."] * 5)), "claudito")
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(PY, "windows"))
tmp = tempfile.mkdtemp()
os.environ.update(LOCALAPPDATA=tmp, USERPROFILE=os.path.join(tmp, "nadie"), CLAUDE_CONFIG_DIR=os.path.join(tmp, "claude"))
for v in ("CLAUDE_PROJECT_DIR", "LC_ALL", "LC_TIME"):
    os.environ.pop(v, None)
os.environ["LANG"] = "es"
import compat
compat.setup_env()
import activity, answers, daylog, gravity, insights, install, limits, planusage, seasons, skins, updater, chimes

R = random.Random(20261226)
T0 = 1797700000.0
out = {}


class Reloj:
    ahora = T0


hook = compat.load_script("claudito-hook")


class Tiempo:
    def __getattr__(self, n):
        import time
        return (lambda: Reloj.ahora) if n == "time" else getattr(time, n)


hook.time = Tiempo()

# ---- El gancho: secuencias de sucesos y el estado tras cada uno ----
EDICION = [("a\nb\nc\n", "a\nx\nc\nd\n"), ("", "uno\r\ndos"), ("x\ny\nx\ny", "y\nx\ny\nx\n"), ("igual", "igual")]
HERR = ["Read", "Edit", "Write", "MultiEdit", "NotebookEdit", "Bash", "PowerShell", "Grep", "WebFetch", "WebSearch", "Agent", "Skill", "Artifact", "AskUserQuestion", "ExitPlanMode", "mcp__x__y",
        "TodoWrite", "TaskCreate", "TaskUpdate", "Rara", "Workflow"]


def entrada(h):
    o, n = R.choice(EDICION)
    return {"Read": {"file_path": r"C:\x\uno.py"}, "Edit": {"file_path": R.choice(["C:/x/dos.rs", r"C:\x\tres.md"]), "old_string": o, "new_string": n},
            "Write": {"file_path": "/a/b/c.txt", "content": n}, "MultiEdit": {"file_path": "q.txt", "edits": [{"old_string": o, "new_string": n}, 3, {"old_string": n, "new_string": o}]},
            "NotebookEdit": {"notebook_path": "n.ipynb", "new_source": n}, "Bash": R.choice([{"command": "ls   -la\n  x", "description": ""}, {"command": "y" * 80}, {"command": "z", "description": "Mira la carpeta"}]),
            "PowerShell": {"command": "Get-Item ñandú"}, "Grep": {"pattern": "a+b"}, "WebFetch": {"url": "https://example.com/una/cosa"}, "WebSearch": {"query": "qué hora es"}, "Agent": {"description": "busca"},
            "Skill": {"skill": "deploy"}, "Artifact": R.choice([{}, {"action": "list"}]), "TodoWrite": {"todos": [{"status": "completed"}, {"status": "in_progress"}, {}]},
            "TaskCreate": {"subject": "s"}, "TaskUpdate": {"taskId": R.choice(["1", "2", 3]), "status": R.choice(["completed", "in_progress", "deleted"])}}.get(h, {"q": 1})


def suceso():
    n = R.choice(["SessionStart", "UserPromptSubmit", "PreToolUse", "PreToolUse", "PreToolUse", "PostToolUse", "PostToolUse", "PostToolUse", "PostToolUseFailure", "PermissionRequest", "PermissionRequest", "Notification", "Stop",
                  "SessionEnd", "SubagentStart", "SubagentStop", "PreCompact", "Otro"])
    ev = {"hook_event_name": n, "session_id": R.choice(["s1", "s1", "s1", "s2"]), "cwd": R.choice([r"C:\nada\proyecto", r"C:\nada\otro\\"])}
    if R.random() < 0.3 or n.startswith("Subagent"):
        ev["agent_id"] = R.choice(["a1", "a2"])
    if n == "SubagentStart":
        ev["agent_type"] = "Explore"
    if n == "SessionStart":
        ev["source"] = R.choice(["startup", "compact", "clear"])
    if n == "PreCompact":
        ev["trigger"] = R.choice(["manual", "auto"])
    if n == "Notification":
        ev["message"] = R.choice(["Claude is waiting for your input", "Claude needs your permission to use Bash"])
        if R.random() < 0.7:
            ev["notification_type"] = R.choice(["permission_prompt", "idle_prompt", "elicitation_complete", "agent_needs_input"])
    if "Tool" in n or n == "PermissionRequest":
        ev["tool_name"] = R.choice(HERR)
        ev["tool_input"] = entrada(ev["tool_name"])
        if ev["tool_name"] == "TaskCreate":
            ev["tool_response"] = R.choice([{"task": {"id": "1"}}, {"task": {"id": 3}}, "Task #2 created", "nada"])
    return ev


def estado():
    try:
        with open(hook.STATE, encoding="utf-8") as f:
            d = json.load(f)
        d.pop("updated", None)
        return d
    except OSError:
        return None


out["gancho"], estados = [], []
for _ in range(60):
    if os.path.exists(hook.STATE):
        os.unlink(hook.STATE)
    Reloj.ahora, sec = T0, []
    anterior = None
    for _ in range(25):
        Reloj.ahora = round(Reloj.ahora + R.choice([0.2, 0.9, 1, 4, 30, 1000, 90000, -0.1]), 1)
        # Repetir la herramienta anterior en otra fase, que es lo normal.
        ev = suceso()
        if anterior and "tool_name" in anterior and "tool_name" in ev and R.random() < 0.6:
            ev["tool_name"], ev["tool_input"] = anterior["tool_name"], anterior["tool_input"]
        anterior = ev
        sys.stdin = io.StringIO(json.dumps(ev))
        hook.main()
        sec.append([Reloj.ahora, ev, estado()])
    out["gancho"].append(sec)
    estados += copy.deepcopy([sec[-1][2], sec[12][2]])
sys.stdin = sys.__stdin__

# ---- Qué enseñar, los avisos y los sonidos ----
out["seguidor"] = []
for e in estados:
    if not e:
        continue
    t, a = activity.Tracker(), activity.Notifier(T0 - 10)
    c = activity.Chimes(T0 - 10)
    ahora = max(v["ts"] for v in e["sessions"].values()) if e["sessions"] else T0
    sec = []
    for _ in range(8):
        ahora = round(ahora + R.choice([0.5, 1, 2, 5, 7, 700, 1900]), 1)
        reg = None
        if R.random() < 0.8:
            reg = {s: {"status": R.choice(["busy", "waiting", "idle"]), "since": round(ahora - R.choice([0.5, 3, 40, 2000]), 1), "desktop": R.random() < 0.3, "pid": R.randrange(1, 9999),
                       "project": "p", "name": R.choice(["", "Mi sesión"])} for s in ("s1", "s2", "s3", "s4", "s5") if R.random() < 0.5}
        for s in e["sessions"].values():
            if R.random() < 0.1:
                s["project"] = "scratch-2026-12-14-4d58fa"
        texto = json.dumps(e)
        v, vs = t.update(texto, copy.deepcopy(reg), ahora)
        otros, mas = activity.crowd(vs, v)
        sec.append([texto, reg, ahora, v, vs, [x["session"] for x in otros], mas, sorted([k, x["session"], round(s, 3)] for k, x, s in a.update(vs, ahora)), c.update(vs, ahora)])
    out["seguidor"].append(sec)

# ---- Líneas ----
txt = lambda: "".join(R.choice(["a\n", "b\n", "c\r\n", "\n", "d\r", "e\u2028", "a\n"]) for _ in range(R.randrange(12))) + R.choice(["", "fin"])
out["lineas"] = [[a, b, *hook.lines_changed("Edit", {"old_string": a, "new_string": b})] for a, b in ((txt(), txt()) for _ in range(400))]

# ---- Límites ----
out["limites"] = []
for _ in range(400):
    ahora, reset = T0, R.choice([None, T0 + R.randrange(-100, 18000), T0 + R.randrange(0, 700000)])
    m, p = [], R.uniform(0, 60)
    for k in range(R.randrange(0, 14)):
        p += R.choice([0, 0, 0.5, 3, 9])
        m = insights.record(m, T0 - 3000 + k * R.choice([30, 200, 230]), round(p, 1), R.choice([reset, reset, None if reset is None else reset + 60]))
    pct = round(min(100, p + R.choice([0, 1, 5])), 1)
    w5, w7 = R.choice([0.0, (reset or 0) + 30]), R.choice([0.0, 5.0])
    out["limites"].append([m, ahora, pct, reset, insights.record(list(m), ahora, pct, reset), insights.forecast(m, ahora, pct, reset), insights.limit_warning(m, ahora, pct, reset, w5), w5,
                           insights.week_pace(pct, reset, ahora), insights.week_warning(pct, reset, ahora, w7), w7])
out["limites_texto"] = []
for _ in range(80):
    l = {k: {"percent": R.choice([0, 12.4, 55, 79.6, 80, 100]), "resetsAt": R.choice([None, T0 - 5, T0 + 900])} for k in ("five_hour", "seven_day") if R.random() < 0.8}
    f = limits.rows({"live": {"limits": l}}, T0)
    out["limites_texto"].append([l, limits.text(f, lambda t: "HH"), limits.strained(f), limits.closest(f)])
out["encajar"] = [[v, limits.fit(v)] for v in (["Claudito"], ["Claudito: " + "x" * 200, "Hoy: 3 k", "Plan: 5 h 12 %"], ["a" * 127], ["a" * 128], ["ñ" * 126, "b"])]

# ---- El día ----
out["dia"] = []
MODOS = ["build", "terminal", "thinking", "thinking", "idle", "waiting", "sleep", "search"]
for _ in range(60):
    log, ahora, sec = None, T0, []
    for _ in range(30):
        ahora = round(ahora + R.choice([0.5, 1, 10, 30, 400]), 1)
        v = {s: {"mode": R.choice(MODOS), "project": R.choice(["p", "q"])} for s in ("s1", "s2") if R.random() < 0.8}
        log = insights.track_all(log, ahora, v)
        sec.append([ahora, [[k, x["mode"], x["project"]] for k, x in v.items()]])
    out["dia"].append([sec, copy.deepcopy(log), insights.summary(log, ahora), ahora])

# ---- Las conversaciones ----
uso = compat.load_usage()
iso = lambda t: dt.datetime.fromtimestamp(t, dt.timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


def conversacion(n):
    v, t = [], T0 - R.randrange(0, 40) * 86400 - R.randrange(0, 80000)
    for i in range(n):
        t += R.choice([2, 40, 200, 400, 30000, 86400]) + i / 1000
        if t >= T0:
            t = T0 - 70000 + i * 300 + n / 1000
        s = {"timestamp": iso(t), "sessionId": R.choice(["u", "w"]) + str(n), "cwd": R.choice([r"C:\nada\proyecto", "C:/nada/otro/", "", r"C:\a\Scratch-Workspaces\x\y"]), "isSidechain": R.random() < 0.1}
        if R.random() < 0.7:
            s.update(type="assistant", message={"id": f"m{R.randrange(n)}", "model": R.choice(["claude-opus-5-6", "claude-haiku-5-5", "<synthetic>"]),
                     "usage": {"input_tokens": R.randrange(99), "output_tokens": R.randrange(9999), "cache_creation_input_tokens": R.randrange(999), "cache_read_input_tokens": R.choice([None, 5000])},
                     "content": R.choice([[{"type": "text", "text": "hola"}], [{"type": "text"}, {"type": "tool_use", "name": R.choice(HERR)}]])})
        else:
            s.update(type="user", message={"content": R.choice(["hola", [{"type": "tool_result"}], [{"type": "text"}]])})
        v.append(json.dumps(s))
    return "\n".join(v + ["{roto \"assistant\" \"usage\" \"timestamp\""])


class Fecha(dt.date):
    @classmethod
    def today(cls):
        return dt.date.fromtimestamp(T0)


falso = type("dt", (), {k: getattr(dt, k) for k in ("datetime", "timedelta", "time", "timezone")})
falso.date = Fecha
uso.dt = falso
textos = [conversacion(n) for n in (1, 5, 30, 80, 120, 200)]
carpeta = os.path.join(tmp, "conv")
os.makedirs(carpeta)
rutas = []
for i, t in enumerate(textos):
    r = os.path.join(carpeta, f"{i}.jsonl")
    with open(r, "w", encoding="utf-8", newline="\n") as f:
        f.write(t)
    os.utime(r, (T0, T0))
    rutas.append(r)
leidas = [uso.parse_file(r) for r in rutas]
out["uso"] = [textos, leidas, uso.totals(leidas), T0]
out["hoy"] = daylog.today(rutas, T0, uso.project_of)
ini = dt.datetime.combine(dt.date.fromtimestamp(T0), dt.time()).timestamp()
dias = [T0 - 86400 * k for k in range(0, 400, 7)]
out["medianoche"] = [[t, dt.datetime.combine(dt.date.fromtimestamp(t), dt.time()).timestamp(), dt.date.fromtimestamp(t).isoformat()] for t in dias]
out["epoca"] = [[s, planusage._when(s)] for s in ("2026-12-26T09:49:59.5+00:00", "2026-12-26T09:49:59Z", "2026-12-26T09:49:59.123456-06:00", "mal", "2026-12-26T09:49:59+05:30")]

# ---- La línea de estado ----
estatus = open(os.path.join(PY, "claudito-statusline"), encoding="utf-8").read()
partes = estatus.split("def spanish():")[1]
out["linea"] = []
Reloj.ahora = T0
for d in ({}, {"model": {"display_name": "Opus 5.6"}, "context_window": {"used_percentage": 41.6}, "rate_limits": {"five_hour": {"used_percentage": 12.2, "resets_at": T0 + 3000}, "seven_day": {"used_percentage": 60, "resets_at": T0 + 300000}}},
          {"rate_limits": {"five_hour": {"used_percentage": 99.5, "resets_at": T0 - 1}, "seven_day": {}}}):
    dicho = []
    exec(compile("def spanish():" + partes, "x", "exec"), {"data": d, "os": os, "time": hook.time, "print": dicho.append})
    out["linea"].append([d, dicho[0]])

# ---- Lo demás ----
out["ropa"] = [[d.month, d.day, p, seasons.season_on(d, p in seasons.SOUTHERN), seasons.holiday_on(d, p)] for d in (dt.date(2028, 1, 1) + dt.timedelta(days=k) for k in range(366)) for p in ("MX", "AR", "ES", "GT")]
out["pieles"] = {n: skins.colors(n, "#0078D4") for n in skins.NAMES}
out["sonidos"] = {n: hashlib.sha256(chimes.wav_bytes(chimes.TUNES[n])).hexdigest() for n in chimes.TUNES}
caja = lambda: (lambda x, y: [x, y, x + R.randrange(120, 900), y + R.randrange(50, 700)])(R.randrange(-100, 1500), R.randrange(-50, 900))
out["gravedad"] = []
for _ in range(400):
    v = [(i + 1, tuple(caja())) for i in range(R.randrange(6))]
    x, pies = R.randrange(0, 1900), R.randrange(0, 1000)
    e, h = gravity.landing(v, x, pies, 1032)
    out["gravedad"].append([v, x, pies, e, h, gravity.still_there(v, 2, x, pies)])
PREGUNTAS = [("Bash", {"command": c}) for c in ("ls -la", "  ", "", "a\nb\n", "\n".join("x" * 14), "\n".join("x" * 11), "z" * 500, "z" * 501, "echo \u202e x", "a\u200bb", "a\u00a0b", "tab\ty", "ñandú 'x' \"y\" \\z", "日本語 🎉", "a\rb", "\x07", "\ue000"
             )] + [("Bash", {"command": "ls", "dangerouslyDisableSandbox": True}), ("Bash", {"command": 3}), ("Edit", {"file_path": "x"}), ("Read", {"file_path": r"C:\x y.txt"}), ("WebFetch", {"url": "https://example.com"}), ("Bash", None)]
out["preguntas"] = [[h, a, answers.question(h, a)] for h, a in PREGUNTAS]


def version(tag="v2.0.0", nombre="Claudito-Setup-2.0.0.exe", digest="sha256:" + "ab" * 32, sig=True, previa=False, base=updater.DOWNLOADS):
    a = [{"name": nombre, "browser_download_url": f"{base}{tag}/{nombre}", "digest": digest}]
    if sig:
        a.append({"name": nombre + ".sig", "browser_download_url": f"{base}{tag}/{nombre}.sig"})
    return json.dumps({"tag_name": tag, "draft": False, "prerelease": previa, "assets": a})


out["versiones"] = [[t, updater.newer_release(t, "1.7.0")] for t in (version(), version(sig=False), version(previa=True), version(digest="sha256:zz"), version(digest=None), version(tag="v1.7.0", nombre="Claudito-Setup-1.7.0.exe"),
                    version(nombre="Otro.exe"), version(base="https://example.com/"), version(tag="2.0.0"), "{", "[]")]
out["firmado"] = updater.signed_text("2.0.0", "ab" * 32).decode()

# ---- settings.json ----
otro = {"hooks": [{"type": "command", "command": "mi-gancho"}]}
AJ = [{}, {"model": "opus", "hooks": {"Stop": [otro]}, "statusLine": {"type": "command", "command": "mi-linea"}},
      {"hooks": {"Stop": [otro, {"hooks": [{"command": "py C:/v/claudito_hook.py"}, {"command": "queda"}]}], "PermissionRequest": [{"hooks": [{"command": "py claudito_answer.py", "timeout": 600}]}]},
       "statusLine": {"command": "py claudito_statusline.py"}}, {"hooks": {"Raro": [{"hooks": [{"command": "claudito-hook"}]}]}, "ñ": "é"}]
install.command = lambda s: {install.HOOK: '"C:/x y/claudito-cc.exe" claudito-hook', install.STATUS: '"C:/x y/claudito-cc.exe" claudito-statusline', install.ANSWER: '"C:/x y/claudito-cc.exe" claudito-answer'}[s]
out["conectar"] = []
sys.stdout = io.StringIO()
r = os.path.join(tmp, "settings.json")
for a in AJ:
    def con(f):
        with open(r, "w", encoding="utf-8") as g:
            json.dump(a, g)
        f()
        with open(r, encoding="utf-8") as g:
            return g.read()
    out["conectar"].append([a, con(lambda: install.install_settings(r)), con(lambda: install.uninstall_settings(r)), con(lambda: install.set_answer(True, r)), con(lambda: install.set_answer(False, r))])
sys.stdout = sys.__stdout__

with open(os.path.join(AQUI, "python.json"), "w", encoding="utf-8", newline="\n") as f:
    json.dump(out, f, ensure_ascii=False, separators=(",", ":"))
print({k: len(v) for k, v in out.items()}, os.path.getsize(os.path.join(AQUI, "python.json")))
