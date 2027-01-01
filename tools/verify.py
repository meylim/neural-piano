"""Verify the extracted source tree without importing project modules."""
from hashlib import sha256
from pathlib import Path
base = Path(__file__).resolve().parents[1]
seen = set()
for line in (base / 'SHA256.txt').read_text(encoding='utf-8').splitlines():
    digest, name = line.split('  ', 1)
    target = (base / name).resolve()
    if not target.is_relative_to(base) or name in seen or sha256(target.read_bytes()).hexdigest() != digest:
        raise SystemExit('Mismatch: ' + name)
    seen.add(name)
print(len(seen), 'source hashes verified')
