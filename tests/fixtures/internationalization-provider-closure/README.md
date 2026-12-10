# Pinned French catalog reference (not an appearance capture)

Source: `packages/core/locales/fr-FR.json` in meta/astryx at
`476a3153417dbf75c565f7df05b0784e94ddd59e` (MIT; copyright Meta Platforms,
Inc. and affiliates).

Source SHA-256: `4aa9f0a3fae073798a80c76b4e56ec0622b3293da8f3952ebf9a0e50f7c568ba`.

Reproduce independently of the Rust projection:

```sh
curl -fLsS https://raw.githubusercontent.com/meta/astryx/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/locales/fr-FR.json -o /tmp/fr-FR-reference.json
python3 - <<'PY'
import json
from pathlib import Path
catalog = json.loads(Path('/tmp/fr-FR-reference.json').read_text())
rows = sorted((key, entry['defaultMessage']) for key, entry in catalog.items())
assert len(rows) == 365
assert all('\n' not in key + text and '\t' not in key + text for key, text in rows)
Path('tests/fixtures/internationalization-provider-closure/fr-FR-default-messages.tsv').write_text(
    ''.join(key + '\t' + text + '\n' for key, text in rows)
)
PY
```

`shipped_french_catalog_matches_every_pinned_default_message` compares every
key/value pair, including ICU message text, against the actual imported Rust
catalog. This is a catalog-content comparison, not a visual parity test.
