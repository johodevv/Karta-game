"""One-time, scoped literal migration. User data and game codes are never translated."""
from pathlib import Path
import json
import re

root = Path(__file__).resolve().parent.parent
catalog = json.loads((root / "web/locales/strings.json").read_text(encoding="utf-8"))
backup = root / "work/i18n/before-literal-migration"
backup.mkdir(parents=True, exist_ok=True)
quoted = re.compile(r"'((?:\\.|[^'\\\n])*)'")
for name in ("app.js", "admin.js", "social.js", "chat.js", "voice.js"):
    file = root / "web" / name
    before = file.read_text(encoding="utf-8")
    if (backup / name).exists():
        raise RuntimeError("Migration has already run; review existing changes instead of rerunning.")
    def literal(match):
        value = match[1]
        if value in catalog:
            return "I18n.t(" + json.dumps(value, ensure_ascii=False) + ")"
        if "<" in value and ">" in value and "${" not in value and "`" not in value:
            return "`" + value + "`"
        return match[0]
    after = quoted.sub(literal, before)
    for key in sorted(catalog, key=len, reverse=True):
        translated = "${h(I18n.t(" + json.dumps(key, ensure_ascii=False) + "))}"
        # Only known, static HTML label text or selected human-readable attributes.
        # Expressions containing player names, IDs, roles, or chat bodies are untouched.
        after = after.replace(">" + key + "<", ">" + translated + "<")
        for attr in ("placeholder", "aria-label", "title"):
            after = after.replace(attr + '="' + key + '"', attr + '="' + translated + '"')
    if file.read_text(encoding="utf-8") != before:
        raise RuntimeError(f"Concurrent edit detected: {name}")
    (backup / name).write_text(before, encoding="utf-8")
    file.write_text(after, encoding="utf-8")
    print(f"Migrated static labels: {name}")
