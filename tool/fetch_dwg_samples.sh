#!/usr/bin/env bash
# DWG okuyucu testleri için örnek dosyaları indirir (depoya eklenmez).
# Kaynak: LibreDWG test verileri; yalnızca test girdisi olarak kullanılır,
# hiçbir kodu uygulamaya dahil edilmez.
set -euo pipefail
DIR="${1:-$(dirname "$0")/../rust/target/dwg-samples}"
mkdir -p "$DIR"
BASE=https://raw.githubusercontent.com/LibreDWG/libredwg/master/test/test-data
for f in example_2000 example_2004 example_2007 example_2010 example_2013 example_2018 sample_2000 sample_2018; do
  for ext in dwg dxf; do
    out="$DIR/$f.$ext"
    [ -s "$out" ] && continue
    curl -fsSL --retry 3 -o "$out" "$BASE/$f.$ext" || { rm -f "$out"; echo "indirilemedi: $f.$ext" >&2; }
  done
done
echo "$DIR"
