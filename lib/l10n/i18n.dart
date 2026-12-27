import 'dart:ui' show PlatformDispatcher;

import 'strings.g.dart';

/// Desteklenen diller (Türkçe kaynak dildir).
const supportedLangs = ['tr', 'en', 'de', 'ru', 'es'];

/// Dil adları, her biri kendi dilinde.
const langNames = {
  'tr': 'Türkçe',
  'en': 'English',
  'de': 'Deutsch',
  'ru': 'Русский',
  'es': 'Español',
};

/// Uygulama dili.
///
/// Metinler kaynakta Türkçe yazılır ve `tr('…')` ile sarılır; çeviriler
/// `l10n/app.tsv` dosyasındadır (`tool/gen_l10n.py` ile
/// `strings.g.dart` üretilir). Çevirisi olmayan metin Türkçe gösterilir.
class I18n {
  I18n._();

  static String lang = 'tr';

  /// Dil değişince çağrılır (motor mesajlarının dilini ayarlamak için).
  static void Function(String lang)? onChange;

  /// Cihaz dili destekleniyorsa o, değilse İngilizce.
  static String systemLang() {
    final c = PlatformDispatcher.instance.locale.languageCode.toLowerCase();
    return supportedLangs.contains(c) ? c : 'en';
  }

  /// [pref] boşsa cihaz dili kullanılır.
  static void apply(String pref) {
    lang = supportedLangs.contains(pref) ? pref : systemLang();
    onChange?.call(lang);
  }

  static int get _col => supportedLangs.indexOf(lang) - 1;
}

/// Türkçe kaynak metni geçerli dile çevirir.
String tr(String s) {
  if (I18n.lang == 'tr') return s;
  final row = kStrings[s];
  if (row == null) return s;
  final v = row[I18n._col];
  return v.isEmpty ? s : v;
}

/// Sayı 1 olduğunda kullanılan tekil biçimler (en, de, es). Türkçede
/// sayıdan sonra ad tekil kalır; Rusça çeviriler sayıdan bağımsız yazıldı.
/// Anahtar -> (sayının yer tutucu sırası, [en, de, es]).
const Map<String, (int, List<String>)> _singular = {
  '{0} nesne seçili': (0, ['{0} object selected', '{0} Objekt ausgewählt', '{0} objeto seleccionado']),
  '{0} nesne seçildi': (0, ['{0} object selected', '{0} Objekt ausgewählt', '{0} objeto seleccionado']),
  '{0} nesne': (0, ['{0} object', '{0} Objekt', '{0} objeto']),
  '{0} katman': (0, ['{0} layer', '{0} Layer', '{0} capa']),
  '{0} kenar': (0, ['{0} edge', '{0} Kante', '{0} arista']),
  '{0} nokta · sonraki nokta': (0, ['{0} point · next point', '{0} Punkt · nächster Punkt', '{0} punto · punto siguiente']),
  '{0} uyarı: {1}': (0, ['{0} warning: {1}', '{0} Warnung: {1}', '{0} aviso: {1}']),
  'Dışa aktarıldı · {0} öğe yazılamadı': (0, ['Exported · {0} item could not be written', 'Exportiert · {0} Element konnte nicht geschrieben werden', 'Exportado · no se pudo escribir {0} elemento']),
  '{0} · {1} çizim': (1, ['{0} · {1} drawing', '{0} · {1} Zeichnung', '{0} · {1} dibujo']),
};

/// Yer tutuculu metin: `trf('{0} nesne seçili', [n])`.
String trf(String s, List<Object?> args) {
  var r = tr(s);
  final one = _singular[s];
  if (one != null && one.$1 < args.length && args[one.$1] == 1) {
    final i = const {'en': 0, 'de': 1, 'es': 2}[I18n.lang];
    if (i != null) r = one.$2[i];
  }
  for (var i = 0; i < args.length; i++) {
    r = r.replaceAll('{$i}', '${args[i]}');
  }
  return r;
}
