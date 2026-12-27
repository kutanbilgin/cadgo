#!/usr/bin/env python3
"""lib/ altındaki tr('…'), trf('…', …) ve `// l10n` satırlarındaki metinleri
listeler. Test ve çeviri eksiği denetimi için kullanılır.
Çıktı: her satırda bir anahtar (satır sonları \\n olarak)."""
import re, pathlib, sys

root = pathlib.Path(__file__).resolve().parent.parent
LIT = r"'((?:[^'\\]|\\.)*)'"


def unescape(s):
    return re.sub(r"\\(.)", lambda m: {'n': '\n', 't': '\t'}.get(m.group(1), m.group(1)), s)


def keys():
    out = []
    for f in sorted((root / 'lib').rglob('*.dart')):
        if f.name == 'strings.g.dart':
            continue
        src = f.read_text(encoding='utf-8')
        for m in re.finditer(r"\btrf?\(\s*" + LIT, src):
            out.append(unescape(m.group(1)))
        for m in re.finditer(r"\btrf?\(\s*'''(.*?)'''", src, re.S):
            out.append(re.sub(r'^[ \t]*\n', '', m.group(1), count=1))
        lines = src.split('\n')
        for i, line in enumerate(lines):
            if '// l10n' not in line:
                continue
            if line.rstrip().endswith('// l10n') and "'''" in lines[i + 1]:
                # çok satırlı sabit
                rest = '\n'.join(lines[i + 1:])
                m = re.search(r"'''(.*?)'''", rest, re.S)
                out.append(re.sub(r'^[ \t]*\n', '', m.group(1), count=1))
                continue
            code = line.split('// l10n')[0]
            for m in re.finditer(LIT, code):
                s = m.group(1)
                if re.search(r'[A-Za-zÇĞİÖŞÜçğıöşü]{2,}', s) and not re.fullmatch(r'[a-z]{1,3}', s):
                    out.append(unescape(s))
    seen, res = set(), []
    for k in out:
        # yalnızca yer tutucu ve işaretten oluşan metin çevrilmez
        if not re.search(r'[0-9A-Za-zÇĞİÖŞÜçğıöşü]{2,}', re.sub(r'\{\d+\}', '', k)):
            continue
        if k not in seen:
            seen.add(k)
            res.append(k)
    return res


if __name__ == '__main__':
    for k in keys():
        print(k.replace('\n', '\\n'))
