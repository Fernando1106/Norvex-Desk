"""The key that signs Norvex Desk's updates.

    python tools/norvex/make_key.py            # makes it, once: keeps the private half outside the repository and writes the
                                               # public half into src/update_metadata.rs
    python tools/norvex/make_key.py --check    # NORVEX_UPDATE_KEY is the pair of the key in the program (release workflow)
    python tools/norvex/make_key.py --sign F --version 1.5.6 --tag norvex-1.5.6 --releases URL    # (release workflow)

Whoever has the private half can install anything on every PC with Norvex Desk. Without it, installed copies cannot be updated.
"""
import argparse
import base64
import datetime
import os
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCE = ROOT / "src" / "update_metadata.rs"
TOOL = ROOT / "res" / "update" / "generate_update_metadata.py"
PRIVATE = pathlib.Path.home() / ".norvex" / "norvex-desk-update.key"
KEY = re.compile(r"(const TRUSTED_UPDATE_KEYS.*?public_key: \[)([^\]]*)(\])", re.S)


def ed25519():
    try:
        from cryptography.hazmat.primitives.asymmetric import ed25519 as module
    except ImportError:
        sys.exit("Falta una librería. Instálala con:  python -m pip install cryptography")
    return module


def public_of(seed):
    return ed25519().Ed25519PrivateKey.from_private_bytes(seed).public_key().public_bytes_raw()


def make():
    source = SOURCE.read_bytes().decode("utf-8")
    current = bytes(int(n) for n in KEY.search(source).group(2).replace("\n", " ").split(",") if n.strip())
    if PRIVATE.exists():
        seed = base64.b64decode(PRIVATE.read_text().strip(), validate=True)
        if public_of(seed) == current:
            sys.exit(f"La clave ya está hecha y puesta en el programa. La parte privada está en {PRIVATE}")
        if any(current):
            sys.exit(f"{PRIVATE} no es la pareja de la clave del programa. No se ha cambiado nada.")
    elif any(current):
        sys.exit("El programa ya tiene una clave y su parte privada no está en este equipo. Cambiarla dejaría sin actualizaciones a "
                 "las copias instaladas. No se ha cambiado nada.")
    else:
        seed = os.urandom(32)
        PRIVATE.parent.mkdir(exist_ok=True)
        with open(PRIVATE, "x") as file:
            file.write(base64.b64encode(seed).decode())
    numbers = [str(n) for n in public_of(seed)]
    lines = "".join(f"        {', '.join(numbers[i:i + 16])},\n" for i in range(0, 32, 16))
    SOURCE.write_bytes(KEY.sub(lambda m: f"{m[1]}\n{lines}    {m[3]}", source, count=1).encode("utf-8"))
    print(f"Hecho. La parte pública está en {SOURCE.relative_to(ROOT)} (hay que subirla).")
    print(f"La parte privada está en {PRIVATE}: haz una copia de seguridad y no la compartas.")
    print("Cópiala al portapapeles para el secreto NORVEX_UPDATE_KEY de GitHub con:")
    print(f'    Get-Content "{PRIVATE}" | Set-Clipboard')


def tool_env():
    """The names the original's signing tool reads."""
    encoded = os.environ.get("NORVEX_UPDATE_KEY", "").strip()
    if not encoded:
        sys.exit("The secret NORVEX_UPDATE_KEY is missing: see NORVEX.md")
    public = base64.b64encode(public_of(base64.b64decode(encoded, validate=True))).decode()
    return {**os.environ, "RUSTDESK_UPDATE_ED25519_SEED": encoded, "RUSTDESK_UPDATE_ED25519_PUBLIC_KEY": public}


def tool(env, *arguments):
    subprocess.run([sys.executable, str(TOOL), *arguments], cwd=ROOT, env=env, check=True)


def sign(args):
    env = tool_env()
    program = pathlib.Path(args.sign)
    metadata = program.with_name("norvexdesk-update.json")
    signature = program.with_name("norvexdesk-update.json.sig")
    release = ["--version", args.version, "--release-id", args.tag, "--package-id", "rustdesk", "--release-base-url", args.releases]
    now = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    tool(env, "sign", "--artifact", "windows", "x86_64", "exe", str(program), *release, "--published-at", now,
         "--metadata-out", str(metadata), "--signature-out", str(signature))
    tool(env, "verify", "--metadata", str(metadata), "--signature", str(signature), "--artifact", str(program), *release)


def main():
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
        sys.stderr.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--sign")
    parser.add_argument("--version")
    parser.add_argument("--tag")
    parser.add_argument("--releases")
    args = parser.parse_args()
    if args.check:
        tool(tool_env(), "check-key")
    elif args.sign:
        sign(args)
    else:
        make()


if __name__ == "__main__":
    main()
