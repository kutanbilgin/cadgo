import 'dart:convert';
import 'dart:typed_data';

/// CAD dosyalarındaki metinleri çözmek için kod sayfası desteği.
///
/// 2007 öncesi DXF/DWG dosyaları ANSI kod sayfası kullanır ($DWGCODEPAGE).
/// Türkçe çizimler genelde ANSI_1254'tür.

const _cp1252High = [
  0x20AC, 0xFFFD, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, //
  0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0xFFFD, 0x017D, 0xFFFD,
  0xFFFD, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014,
  0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0xFFFD, 0x017E, 0x0178,
];

/// Windows-1251 (Kiril) 0x80..0xBF
const _cp1251High = [
  0x0402, 0x0403, 0x201A, 0x0453, 0x201E, 0x2026, 0x2020, 0x2021, //
  0x20AC, 0x2030, 0x0409, 0x2039, 0x040A, 0x040C, 0x040B, 0x040F,
  0x0452, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014,
  0xFFFD, 0x2122, 0x0459, 0x203A, 0x045A, 0x045C, 0x045B, 0x045F,
  0x00A0, 0x040E, 0x045E, 0x0408, 0x00A4, 0x0490, 0x00A6, 0x00A7,
  0x0401, 0x00A9, 0x0404, 0x00AB, 0x00AC, 0x00AD, 0x00AE, 0x0407,
  0x00B0, 0x00B1, 0x0406, 0x0456, 0x0491, 0x00B5, 0x00B6, 0x00B7,
  0x0451, 0x2116, 0x0454, 0x00BB, 0x0458, 0x0405, 0x0455, 0x0457,
];

List<int> _buildTable(String cp) {
  final t = List<int>.generate(256, (i) => i);
  switch (cp) {
    case '1251':
      for (var i = 0; i < 64; i++) {
        t[0x80 + i] = _cp1251High[i];
      }
      for (var i = 0xC0; i <= 0xFF; i++) {
        t[i] = 0x0410 + (i - 0xC0);
      }
      break;
    case '1254':
      for (var i = 0; i < 32; i++) {
        t[0x80 + i] = _cp1252High[i];
      }
      t[0x8E] = 0xFFFD;
      t[0x9E] = 0xFFFD;
      t[0xD0] = 0x011E; // Ğ
      t[0xDD] = 0x0130; // İ
      t[0xDE] = 0x015E; // Ş
      t[0xF0] = 0x011F; // ğ
      t[0xFD] = 0x0131; // ı
      t[0xFE] = 0x015F; // ş
      break;
    default: // 1252 ve bilinmeyenler
      for (var i = 0; i < 32; i++) {
        t[0x80 + i] = _cp1252High[i];
      }
  }
  return t;
}

final Map<String, List<int>> _tables = {};

/// "ANSI_1254" gibi bir kod sayfası adından numarayı çıkarır.
String codepageNumber(String name) {
  final m = RegExp(r'(\d{3,4})').firstMatch(name);
  return m?.group(1) ?? '1252';
}

/// Baytları verilen ANSI kod sayfasıyla çözer.
String decodeAnsi(List<int> bytes, String codepage) {
  final num = codepageNumber(codepage);
  final table = _tables[num] ??= _buildTable(num);
  final codes = Uint16List(bytes.length);
  for (var i = 0; i < bytes.length; i++) {
    codes[i] = table[bytes[i] & 0xFF];
  }
  return String.fromCharCodes(codes);
}

/// Önce geçerli UTF-8 olup olmadığına bakar; değilse kod sayfasıyla çözer.
String decodeSmart(Uint8List bytes, String codepage) {
  var hasHigh = false;
  for (final b in bytes) {
    if (b >= 0x80) {
      hasHigh = true;
      break;
    }
  }
  if (!hasHigh) return latin1.decode(bytes);
  try {
    return const Utf8Decoder(allowMalformed: false).convert(bytes);
  } on FormatException {
    return decodeAnsi(bytes, codepage);
  }
}

final _unicodeEscape = RegExp(r'\\U\+([0-9A-Fa-f]{4})');
final _mbcsEscape = RegExp(r'\\M\+[0-9]([0-9A-Fa-f]{4})');

/// \U+XXXX kaçışlarını ve %%d gibi özel kodları çözer.
String decodeCadEscapes(String s) {
  if (s.contains('\\')) {
    s = s.replaceAllMapped(_unicodeEscape,
        (m) => String.fromCharCode(int.parse(m.group(1)!, radix: 16)));
    s = s.replaceAllMapped(_mbcsEscape, (m) {
      final v = int.parse(m.group(1)!, radix: 16);
      return String.fromCharCode(v);
    });
  }
  if (s.contains('%%')) {
    s = s.replaceAllMapped(RegExp(r'%%(\d{3}|[dDpPcCuUoO%])'), (m) {
      final g = m.group(1)!;
      switch (g.toLowerCase()) {
        case 'd':
          return '°';
        case 'p':
          return '±';
        case 'c':
          return 'Ø';
        case '%':
          return '%';
        case 'u':
        case 'o':
          return ''; // alt/üst çizgi aç-kapa
        default:
          final code = int.tryParse(g);
          return code != null ? String.fromCharCode(code) : '';
      }
    });
  }
  return s;
}
