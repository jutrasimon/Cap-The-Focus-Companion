"""Change la version de Cap : python scripts/bump.py 1.4.0

L'extension garde sa propre version : elle ne change que si ses fichiers ont changé
(empreinte dans scripts/ext.lock). Sinon chaque version de Cap demanderait de recharger
l'extension pour rien.
"""
import hashlib, json, re, sys
from pathlib import Path

v = sys.argv[1].lstrip("v")
root = Path(__file__).resolve().parent.parent


def set_version(f, ver):
    p = root / f
    data = json.loads(p.read_text(encoding="utf-8"))
    data["version"] = ver
    p.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def ext_hash():
    h = hashlib.sha256()
    for d in ("extension", "firefox"):
        for p in sorted((root / d).rglob("*")):
            if not p.is_file():
                continue
            b = p.read_bytes()
            if p.name == "manifest.json":
                data = json.loads(b.decode("utf-8"))
                data.pop("version", None)
                b = json.dumps(data, sort_keys=True).encode()
            h.update(p.relative_to(root).as_posix().encode() + b"\0" + b)
    return h.hexdigest()


for f in ["src-tauri/tauri.conf.json", "package.json"]:
    set_version(f, v)
cargo = root / "src-tauri/Cargo.toml"
cargo.write_text(re.sub(r'(?m)^version = "[^"]+"', f'version = "{v}"', cargo.read_text(encoding="utf-8"), count=1), encoding="utf-8")

lock = root / "scripts/ext.lock"
now = ext_hash()
if not lock.exists() or lock.read_text(encoding="utf-8").strip() != now:
    for f in ["extension/manifest.json", "firefox/manifest.json"]:
        set_version(f, v)
    lock.write_text(now + "\n", encoding="utf-8")
    print(f"Extension modifiée : elle passe en {v}.")
else:
    ev = json.loads((root / "extension/manifest.json").read_text(encoding="utf-8"))["version"]
    print(f"Extension inchangée : elle reste en {ev}.")
print(f"Version {v}. Ensuite : git commit -am 'v{v} : ...' && git push   (un message qui commence par v{v} publie la version)")
