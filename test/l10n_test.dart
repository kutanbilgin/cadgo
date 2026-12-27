import 'dart:io';

import 'package:cadgo/l10n/i18n.dart';
import 'package:cadgo/l10n/strings.g.dart';
import 'package:flutter_test/flutter_test.dart';

String _unescape(String s) => s.replaceAllMapped(RegExp(r'\\(.)'), (m) => m[1] == 'n' ? '\n' : m[1]!);

void main() {
  test('kaynaktaki her tr()/trf() metninin 4 dilde çevirisi var', () {
    final lit = RegExp(r"\btrf?\(\s*'((?:[^'\\]|\\.)*)'");
    final missing = <String>[];
    for (final f in Directory('lib').listSync(recursive: true).whereType<File>()) {
      if (!f.path.endsWith('.dart') || f.path.endsWith('strings.g.dart')) continue;
      for (final m in lit.allMatches(f.readAsStringSync())) {
        final k = _unescape(m[1]!);
        if (!RegExp(r'[0-9A-Za-zÇĞİÖŞÜçğıöşü]{2,}').hasMatch(k.replaceAll(RegExp(r'\{\d+\}'), ''))) continue;
        final row = kStrings[k];
        if (row == null || row.any((t) => t.isEmpty)) missing.add('${f.path}: $k');
      }
    }
    expect(missing, isEmpty, reason: 'Çevirisi eksik metinler (tool/app_strings.py):\n${missing.join('\n')}');
  });

  test('yer tutucular her dilde korunuyor', () {
    kStrings.forEach((k, row) {
      for (final ph in RegExp(r'\{\d+\}').allMatches(k).map((m) => m[0]!)) {
        for (final t in row) {
          expect(t.contains(ph), isTrue, reason: '$k -> $t');
        }
      }
    });
  });

  test('dil seçimi ve çeviri', () {
    I18n.apply('de');
    expect(tr('Kaydet'), 'Speichern');
    expect(trf('{0} nesne seçili', [3]), '3 Objekte ausgewählt');
    expect(trf('{0} nesne seçili', [1]), '1 Objekt ausgewählt');
    I18n.apply('xx'); // bilinmeyen -> cihaz dili ya da İngilizce
    expect(supportedLangs.contains(I18n.lang), isTrue);
    I18n.apply('tr');
    expect(tr('Kaydet'), 'Kaydet');
    expect(tr('Tabloda olmayan metin'), 'Tabloda olmayan metin');
  });
}
