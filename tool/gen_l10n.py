#!/usr/bin/env python3
"""l10n/app.tsv -> lib/l10n/strings.g.dart

TSV sütunları: tr, en, de, ru, es. Satır sonu metin içinde \\n olarak yazılır.
'#' ile başlayan satırlar açıklamadır.
"""
import pathlib, re, sys

root = pathlib.Path(__file__).resolve().parent.parent
rows = {}
for n, line in enumerate((root / 'l10n/app.tsv').read_text(encoding='utf-8').splitlines(), 1):
    if not line.strip() or line.startswith('#'):
        continue
    cols = line.split('\t')
    if len(cols) != 5:
        sys.exit(f'app.tsv:{n}: 5 sütun bekleniyordu, {len(cols)} var')
    key = cols[0]
    if key in rows:
        sys.exit(f'app.tsv:{n}: tekrar eden anahtar: {key}')
    rows[key] = cols[1:]


def unesc(s):
    return re.sub(r'\\(.)', lambda m: '\n' if m.group(1) == 'n' else m.group(1), s)


def lit(s):
    s = unesc(s)
    return "'" + s.replace('\\', '\\\\').replace("'", "\\'").replace('$', '\\$').replace('\n', '\\n') + "'"


out = ['// Üretilmiş dosya: tool/gen_l10n.py — elle düzenlemeyin.', '// ignore_for_file: lines_longer_than_80_chars', '',
       '/// Türkçe kaynak metin -> [en, de, ru, es]', 'const Map<String, List<String>> kStrings = {']
for k, v in rows.items():
    out.append(f"  {lit(k)}: [{', '.join(lit(x) for x in v)}],")
out.append('};')
(root / 'lib/l10n/strings.g.dart').write_text('\n'.join(out) + '\n', encoding='utf-8')
print(f'{len(rows)} metin yazıldı')
