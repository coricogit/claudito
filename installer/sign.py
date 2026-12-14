"""Signs Claudito's installers, so that the installed copies accept them.

    py installer\\sign.py keygen               once: makes the keys
    py installer\\sign.py release v1.5.1       signs the installer of a draft
                                              release and adds the signature
    py installer\\sign.py sign <installer.exe> signs a file here (.exe.sig)
    py installer\\sign.py verify <installer.exe>
    py installer\\sign.py passphrase <file.key>  changes a key's passphrase

The keys are Ed25519 (windows/ed25519.py). Each private key is kept in a
file protected by a passphrase, outside the repository: by default in
%USERPROFILE%\\claudito-keys. keygen makes two, "main" and "backup", and
writes their public keys into windows/update_keys.py. Sign with "main";
keep "backup" somewhere else (a USB stick, a password manager) for the day
"main" is lost or stolen, and then publish a version that drops "main".

Run it in a terminal of your own: it asks for the passphrase. Or, to run it
unattended, keygen --random-passphrases <file> makes long random ones and
writes them only to that file (never on screen), and sign and release read
them with --passphrase-file <file>. Move them to a password manager, delete
the file, and change them whenever you like with the passphrase command. Never put a
private key in GitHub (not as a secret either): someone who got into the
account would then have both the release and the signature.
"""
import argparse
import getpass
import hashlib
import hmac
import json
import os
import re
import secrets
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, os.path.join(ROOT, "windows"))

import ed25519  # noqa: E402
import update_keys  # noqa: E402
import updater  # noqa: E402

KEYS_FILE = os.path.join(ROOT, "windows", "update_keys.py")
DEFAULT_DIR = os.path.join(os.path.expanduser("~"), "claudito-keys")
NAMES = ("main", "backup")
INSTALLER = re.compile(r"Claudito-Setup-([0-9.]+)\.exe")

# scrypt as recommended for files (2^15, 8, 1): about 0.1 s and 32 MB.
SCRYPT = {"n": 2 ** 15, "r": 8, "p": 1}


def _keys(passphrase, salt, n, r, p):
    k = hashlib.scrypt(passphrase.encode("utf-8"), salt=salt, n=n, r=r, p=p, maxmem=64 * 1024 * 1024, dklen=64)
    return k[:32], k[32:]


def _stream(key, nonce):
    return hashlib.shake_256(b"claudito key file\0" + key + nonce).digest(32)


def lock(secret, passphrase):
    """The key file's contents: the private key encrypted with the passphrase."""
    salt, nonce = secrets.token_bytes(16), secrets.token_bytes(16)
    enc, mac = _keys(passphrase, salt, **SCRYPT)
    box = bytes(a ^ b for a, b in zip(secret, _stream(enc, nonce)))
    public = ed25519.public_key(secret)
    data = {"format": "claudito-key-1", "public": public.hex(), "kdf": "scrypt", **SCRYPT,
            "salt": salt.hex(), "nonce": nonce.hex(), "box": box.hex()}
    data["mac"] = hmac.new(mac, _authenticated(data), hashlib.sha256).hexdigest()
    return json.dumps(data, indent=2) + "\n"


def _authenticated(data):
    return json.dumps({k: data[k] for k in sorted(data) if k != "mac"}, sort_keys=True).encode()


def unlock(text, passphrase):
    """The private key in a key file; ValueError if the passphrase is wrong."""
    data = json.loads(text)
    if data.get("format") != "claudito-key-1" or data.get("kdf") != "scrypt":
        raise ValueError("not a Claudito key file")
    enc, mac = _keys(passphrase, bytes.fromhex(data["salt"]), data["n"], data["r"], data["p"])
    good = hmac.new(mac, _authenticated(data), hashlib.sha256).hexdigest()
    if not hmac.compare_digest(good, str(data.get("mac"))):
        raise ValueError("wrong passphrase (or the key file was changed)")
    secret = bytes(a ^ b for a, b in zip(bytes.fromhex(data["box"]), _stream(enc, bytes.fromhex(data["nonce"]))))
    if ed25519.public_key(secret).hex() != data["public"]:
        raise ValueError("the key file is damaged")
    return secret


def signature_file(secret, version, digest):
    """The .sig file for an installer: JSON, as updater.signature_ok() reads it."""
    sig = ed25519.sign(secret, updater.signed_text(version, digest))
    return json.dumps({"version": version, "sha256": digest, "key": ed25519.public_key(secret).hex(),
                       "signature": sig.hex()}, indent=2) + "\n"


def keys_module(publics):
    """update_keys.py with these public keys."""
    with open(KEYS_FILE, encoding="utf-8") as f:
        text = f.read()
    body = "".join(f'    "{name}": "{key}",\n' for name, key in publics.items())
    new, n = re.subn(r"^KEYS = \{.*?\}\n", "KEYS = {\n" + body + "}\n", text, count=1, flags=re.M | re.S)
    if n != 1:
        sys.exit(f"{KEYS_FILE}: no KEYS = {{...}} to replace")
    return new


def ask_new_passphrase(name):
    while True:
        first = getpass.getpass(f"Passphrase for the {name} key (12 characters or more): ")
        if len(first) < 12:
            print("Too short.")
        elif getpass.getpass("Again: ") != first:
            print("They don't match.")
        else:
            return first


def passphrase_from(path, key_path):
    """The passphrase of key_path in a passphrase file: lines "<name>.key: <passphrase>",
    or a single line with just the passphrase."""
    with open(path, encoding="utf-8") as f:
        lines = [line.rstrip("\r\n") for line in f if line.strip()]
    name = os.path.basename(key_path)
    for line in lines:
        if line.startswith(name + ": "):
            return line[len(name) + 2:]
    if len(lines) == 1 and not re.match(r"^\S+\.key: ", lines[0]):
        return lines[0]
    sys.exit(f"{path} has no passphrase for {name}")


def keygen(args):
    folder = os.path.abspath(args.dir)
    try:
        inside = os.path.commonpath([folder, ROOT]) == ROOT
    except ValueError:   # another drive
        inside = False
    if inside:
        sys.exit("Keep the keys outside the repository.")
    paths = {name: os.path.join(folder, name + ".key") for name in NAMES}
    if args.random_passphrases and os.path.exists(args.random_passphrases):
        sys.exit(f"{args.random_passphrases} exists already")
    if any(os.path.exists(p) for p in paths.values()) and not args.force:
        sys.exit(f"There are keys in {folder} already (--force makes new ones, and then\n"
                 "the copies installed so far only accept the old ones).")
    keys_module({})   # fails now, not after the keys are made, if update_keys.py can't be updated
    os.makedirs(folder, exist_ok=True)
    publics, chosen = {}, {}
    for name, path in paths.items():
        secret = secrets.token_bytes(32)
        chosen[name] = secrets.token_urlsafe(24) if args.random_passphrases else ask_new_passphrase(name)
        text = lock(secret, chosen[name])
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
        publics[name] = ed25519.public_key(secret).hex()
        print(f"  {path}")
    if args.random_passphrases:
        with open(args.random_passphrases, "x", encoding="utf-8") as f:
            f.writelines(f"{name}.key: {chosen[name]}\n" for name in NAMES)
        print(f"\nRandom passphrases written to {args.random_passphrases} (not shown here).")
    text = keys_module(publics)   # before opening it to write, which empties it
    with open(KEYS_FILE, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print(f"\nPublic keys written to {KEYS_FILE}: commit it.\n"
          f"Now copy {paths['backup']} somewhere safe away from this computer\n"
          "(a USB stick, a password manager) and delete it from here.")


def load_key(path, passphrase_file=None):
    with open(path, encoding="utf-8") as f:
        text = f.read()
    secret = passphrase_from(passphrase_file, path) if passphrase_file else getpass.getpass(f"Passphrase of {path}: ")
    try:
        return unlock(text, secret)
    except ValueError as e:
        sys.exit(str(e))


def change_passphrase(args):
    secret = load_key(args.key, args.passphrase_file)
    new = ask_new_passphrase(os.path.basename(args.key))
    tmp = args.key + ".new"
    with open(tmp, "w", encoding="utf-8") as f:
        f.write(lock(secret, new))
    os.replace(tmp, args.key)
    print(f"New passphrase set for {args.key}.")


def version_of(path):
    m = INSTALLER.fullmatch(os.path.basename(path))
    if not m or not updater.numbers(m.group(1)):
        sys.exit(f"{path}: the installer must be named Claudito-Setup-<version>.exe")
    return m.group(1)


def sign_file(path, secret, retiring=False):
    version, digest = version_of(path), updater.sha256(path)
    text = signature_file(secret, version, digest)
    if retiring:
        # The last version signed with a key that it no longer trusts: only
        # check that the signature is good for that key.
        print("Signing with a key this version no longer trusts: only copies that still trust it will accept it.")
        if not updater.signature_ok(text, version, digest, {"retiring": ed25519.public_key(secret).hex()}):
            sys.exit("The signature doesn't check out.")
    elif not updater.signature_ok(text, version, digest):
        sys.exit("This key isn't one of windows/update_keys.py: the installed copies would refuse it.\n"
                 "(If it is the key being replaced, and the installed copies still trust it, use --retiring-key.)")
    with open(path + ".sig", "w", encoding="utf-8") as f:
        f.write(text)
    print(f"Signed {os.path.basename(path)} (Claudito {version})\n    SHA-256 {digest}\n    -> {path}.sig")
    return path + ".sig"


def sign(args):
    sign_file(args.installer, load_key(args.key, args.passphrase_file), args.retiring_key)


def release(args):
    tag = args.tag if args.tag.startswith("v") else "v" + args.tag
    version = tag[1:]
    if not updater.numbers(version):
        sys.exit(f"{tag} isn't a version tag")
    name = f"Claudito-Setup-{version}.exe"
    gh = shutil.which("gh") or sys.exit("This needs the GitHub CLI (gh).")
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run([gh, "release", "download", tag, "--pattern", name, "--dir", tmp], check=True)
        path = os.path.join(tmp, name)
        print(f"Downloaded {name}\n    SHA-256 {updater.sha256(path)}\n"
              "    (it should be the one in the log of the Installer workflow)")
        sig = sign_file(path, load_key(args.key, args.passphrase_file), args.retiring_key)
        subprocess.run([gh, "release", "upload", tag, sig, "--clobber"], check=True)
    print(f"\nSignature added to {tag}. Publish the release on GitHub when you're ready.")


def verify(args):
    path = args.installer
    version, digest = version_of(path), updater.sha256(path)
    try:
        with open(args.signature or path + ".sig", encoding="utf-8") as f:
            text = f.read()
    except OSError as e:
        sys.exit(str(e))
    ok = updater.signature_ok(text, version, digest)
    print(f"{'Good' if ok else 'BAD'} signature for Claudito {version} (SHA-256 {digest})")
    sys.exit(0 if ok else 1)


def main(argv=None):
    parser = argparse.ArgumentParser(description="Signs Claudito's installers.")
    sub = parser.add_subparsers(dest="command", required=True)
    p = sub.add_parser("keygen", help="make the main and backup keys")
    p.add_argument("--dir", default=DEFAULT_DIR)
    p.add_argument("--force", action="store_true")
    p.add_argument("--random-passphrases", metavar="FILE",
                   help="make random passphrases and write them only to FILE")
    p.set_defaults(run=keygen)
    for name, run, helptext in (("sign", sign, "sign an installer here"),
                                ("release", release, "sign the installer of a GitHub release")):
        p = sub.add_parser(name, help=helptext)
        p.add_argument("tag" if name == "release" else "installer")
        p.add_argument("--key", default=os.path.join(DEFAULT_DIR, "main.key"))
        p.add_argument("--passphrase-file", metavar="FILE")
        p.add_argument("--retiring-key", action="store_true",
                       help="sign with a key this version no longer trusts: the last version signed "
                            "with a lost or exposed key, so that installed copies still accept it")
        p.set_defaults(run=run)
    p = sub.add_parser("passphrase", help="change the passphrase of a key file")
    p.add_argument("key")
    p.add_argument("--passphrase-file", metavar="FILE", help="where the current one is")
    p.set_defaults(run=change_passphrase)
    p = sub.add_parser("verify", help="check an installer's signature")
    p.add_argument("installer")
    p.add_argument("signature", nargs="?")
    p.set_defaults(run=verify)
    args = parser.parse_args(argv)
    args.run(args)


if __name__ == "__main__":
    main()
