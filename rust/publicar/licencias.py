"""Las licencias de las bibliotecas que van dentro de una de las apps, en un solo archivo. Lo usan los hacer.py."""
import glob, json, os, re, subprocess

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(AQUI)
DIANA = "x86_64-pc-windows-gnullvm"
# Las que llevan la letra JetBrains Mono, para cuando la barra está en Omarchy.
CON_LETRA = ("corico-mouse", "corico-rgb", "mini-pantalla", "corico-buds", "claudito")
SUYAS = re.compile(r"^(licen[cs]e|copying|notice|copyright|unlicense)", re.I)


def cargo(*orden):
    c = os.path.join(os.path.expanduser("~"), ".cargo", "bin", "cargo.exe")
    return subprocess.run([c, f"+stable-{DIANA}", *orden], check=True, cwd=RAIZ, capture_output=True, encoding="utf-8").stdout


def hacer(paquete, nombre, salida, slint="con su licencia gratuita (Royalty-free 2.0)"):
    dentro = {tuple(l.split()[:2]) for l in cargo("tree", "-p", paquete, "-e", "normal", "--target", DIANA, "--prefix", "none", "-f", "{p}").splitlines() if l.strip()}
    todos = json.loads(cargo("metadata", "--format-version", "1", "--locked", "--filter-platform", DIANA))["packages"]
    v = sorted((p for p in todos if (p["name"], "v" + p["version"]) in dentro and p["source"]), key=lambda p: p["name"])
    assert len(v) > 100, "faltan bibliotecas"
    textos, lista = {}, []
    for p in v:
        carpeta = os.path.dirname(p["manifest_path"])
        archivos = [a for a in sorted(glob.glob(os.path.join(carpeta, "*")) + glob.glob(os.path.join(carpeta, "LICENSES", "*"))) if os.path.isfile(a) and (SUYAS.match(os.path.basename(a)) or "LICENSES" in a)]
        lista.append(f"{p['name']} {p['version']} · {p['license'] or 'ver su texto'} · {p['repository'] or 'https://crates.io/crates/' + p['name']}")
        for a in archivos:
            with open(a, encoding="utf-8", errors="replace") as f:
                t = f.read().strip()
            textos.setdefault(re.sub(r"\s+", " ", t), (t, []))[1].append(f"{p['name']} {p['version']}")
    if paquete in CON_LETRA:
        lista.append("JetBrains Mono · OFL-1.1 · https://github.com/JetBrains/JetBrainsMono")
        with open(os.path.join(RAIZ, "marco", "ui", "fuentes", "OFL.txt"), encoding="utf-8") as f:
            textos["OFL"] = (f.read().strip(), ["JetBrains Mono"])
    raya = "\n\n" + "=" * 80 + "\n"
    with open(salida, "w", encoding="utf-8-sig", newline="\r\n") as f:
        f.write(nombre + " lleva dentro estas bibliotecas. La ventana está hecha con Slint (https://slint.dev), " + slint + ".\n\n" + "\n".join(lista))
        for t, de in textos.values():
            f.write(raya + "De: " + ", ".join(de) + "\n\n" + t)
        f.write("\n")
    return len(v), len(textos)

