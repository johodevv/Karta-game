"""Create a reviewable Mafia source archive; credentials, DBs and old projects excluded."""
from hashlib import sha256
from pathlib import Path
import json
from zipfile import ZIP_DEFLATED, ZipFile

root = Path(__file__).resolve().parent.parent
output = root / "dist"
output.mkdir(exist_ok=True)
roots = ["crates", "web", "docs"]
files = [root / name for name in (
    "Cargo.toml", "Cargo.lock", "Dockerfile", ".dockerignore", ".gitignore",
    ".env.example", "render.yaml", "README.md", "AGENTS.md",
    "scripts/start-mafia.ps1", "scripts/test-recovery.ps1", "scripts/test-docker.ps1",
    "scripts/test-voice-codec.cjs", "scripts/test-http-flow.cjs", "scripts/build_mafia_reference.py",
    "scripts/build-i18n.py", "scripts/test-i18n.cjs", "scripts/verify.ps1",
    "scripts/package-source.py",
)]
for directory in roots:
    files.extend(p for p in (root / directory).rglob("*") if p.is_file())
files = sorted(set(files))
manifest = []
for file in files:
    relative = file.relative_to(root)
    if file.name.startswith(".env") and file.name != ".env.example":
        raise RuntimeError("Credential file is not permitted")
    if file.suffix.lower() in {".db", ".sqlite3", ".dump", ".exe", ".log"}:
        raise RuntimeError("Runtime data is not permitted")
    manifest.append({"path": relative.as_posix(), "bytes": file.stat().st_size,
                     "sha256": sha256(file.read_bytes()).hexdigest()})
destination = output / "mafia-rust-source.zip"
with ZipFile(destination, "w", compression=ZIP_DEFLATED) as archive:
    for entry in manifest:
        archive.write(root / entry["path"], entry["path"])
    archive.writestr("SOURCE_MANIFEST.json", json.dumps(manifest, indent=2))
with ZipFile(destination) as archive:
    if archive.testzip() is not None:
        raise RuntimeError("Archive validation failed")
print(json.dumps({"archive": str(destination), "files": len(manifest),
                  "bytes": destination.stat().st_size,
                  "sha256": sha256(destination.read_bytes()).hexdigest()}))
