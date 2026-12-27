"""Arma el instalador de RGB, Mini pantalla o Claudito con el .exe ya compilado (./c.sh build --release -p corico-rgb | mini-pantalla | claudito -p claudito-ganchos).

    py publicar/hacer_inno.py rgb|mini|claudito [--prueba <carpeta de salida>]

Usa el Inno Setup que bajó y comprobó ../RGB/installer/build.py. No firma ni publica nada.
"""
import argparse, hashlib, os, re, subprocess, sys

import licencias

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.dirname(AQUI)
HECHO = os.path.join(RAIZ, "target", "x86_64-pc-windows-gnullvm", "release")
ISCC = os.path.join(os.path.dirname(RAIZ), "RGB", "installer", "build", "inno", "tools", "ISCC.exe")
# El AppId, los nombres y el repositorio son los de siempre: así Windows y las copias en Python las tienen por la misma app.
APPS = {
    "rgb": dict(paquete="corico-rgb", carpeta="rgb", Exe="RGB.exe", AppName="RGB", Setup="RGB-Setup", Script="rgb.pyw",
                AppId="4BE6B7F8-A0DB-4DA7-9183-59F3582E4188", Repo="coricogit/corico-rgb"),
    "mini": dict(paquete="mini-pantalla", carpeta="minipantalla", Exe="MiniPantalla.exe", AppName="Mini pantalla", Setup="MiniPantalla-Setup",
                 Script="minipantalla.pyw", AppId="A11DFA65-8981-4F5E-B2B2-48F0CD63642B", Repo="coricogit/corico-minipantalla"),
    # Con dos programas: el muñeco y el de los ganchos de Claude Code.
    "claudito": dict(paquete="claudito", carpeta="claudito", Exe="Claudito.exe", AppName="Claudito", Setup="Claudito-Setup", guion="claudito.iss",
                     Ganchos="claudito-cc.exe", AppId="7C0B7C53-0C0E-4E0B-9A51-3D8C0D1F6A27", Repo="coricogit/claudito"),
}


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("app", choices=APPS)
    a.add_argument("--prueba", metavar="CARPETA", help="con otro nombre, para ensayarlo al lado de la instalada")
    o = a.parse_args()
    d = dict(APPS[o.app])
    guion, paquete, carpeta = d.pop("guion", "app.iss"), d.pop("paquete"), os.path.join(RAIZ, d.pop("carpeta"))
    with open(os.path.join(carpeta, "app", "Cargo.toml"), encoding="utf-8") as f:
        v = re.search(r'^version = "(\d+\.\d+\.\d+)"', f.read(), re.M).group(1)
    exe = os.path.join(HECHO, d["Exe"])
    with open(exe, "rb") as f:
        datos = f.read()
    if v.encode("utf-16-le") not in datos:
        sys.exit(f"Ese {d['Exe']} no es de la {v}: vuelve a compilarlo.")
    if "Ganchos" in d:
        d["Ganchos"] = os.path.join(HECHO, d["Ganchos"])
        with open(d["Ganchos"], "rb") as f:
            datos += f.read()
    # Se publica: sin rutas de este equipo, que llevan el nombre del usuario.
    if os.path.basename(os.path.expanduser("~")).encode() in datos:
        sys.exit(f"Ese {d['Exe']} lleva dentro rutas de tu carpeta: compílalo con ./c.sh build --release.")
    bibliotecas = os.path.join(RAIZ, "target", o.app, "Bibliotecas.txt")
    os.makedirs(os.path.dirname(bibliotecas), exist_ok=True)
    licencia = os.path.join(carpeta, "LICENSE")
    propia = os.path.exists(licencia)
    with open(licencia if propia else os.devnull, encoding="utf-8") as f:
        gpl = "GNU GENERAL PUBLIC" in f.read(300)
    licencias.hacer(paquete, d["AppName"], bibliotecas, *(["que aquí se usa con su licencia GPL-3.0"] if gpl else []))
    salida = os.path.abspath(o.prueba) if o.prueba else os.path.join(HECHO, "instalador")
    d.update(Version=v, Programa=exe, Bibliotecas=bibliotecas, Icono=os.path.join(carpeta, "app", "app.ico"), Out=salida)
    if propia:
        d["Licencia"] = licencia
    if o.prueba:
        d.update(Prueba="1", AppName=d["AppName"] + " prueba", AppId="CORICO-PRUEBA-" + o.app)
    # Con llaves, como el de siempre: sin ellas Windows la tendría por otra app (pasó en RGB 1.2.0). «{{» es una llave en Inno.
    d["Suelto"] = d["AppId"]
    d["AppId"] = "{{" + d["AppId"] + "}"
    subprocess.run([ISCC, "/Qp", *(f"/D{k}={x}" for k, x in d.items()), os.path.join(AQUI, guion)], check=True)
    r = os.path.join(salida, f"{d['Setup']}-{v}.exe")
    with open(r, "rb") as f:
        print(r, os.path.getsize(r), "SHA-256", hashlib.sha256(f.read()).hexdigest())


if __name__ == "__main__":
    main()
