import '../io/text_decoding.dart';

/// MTEXT biçim kodlarını düz metne çevirir (satır sonları korunur).
String mtextToPlain(String raw) {
  final s = decodeCadEscapes(raw);
  final out = StringBuffer();
  var i = 0;
  while (i < s.length) {
    final ch = s[i];
    if (ch == '\\' && i + 1 < s.length) {
      final c = s[i + 1];
      switch (c) {
        case 'P':
        case 'X':
          out.write('\n');
          i += 2;
          continue;
        case '~':
          out.write('\u00A0');
          i += 2;
          continue;
        case '\\':
        case '{':
        case '}':
          out.write(c);
          i += 2;
          continue;
        case 'L':
        case 'l':
        case 'O':
        case 'o':
        case 'K':
        case 'k':
          i += 2;
          continue;
        case 'S':
          // \Spay^payda; veya \Spay/payda; veya pay#payda
          final end = s.indexOf(';', i + 2);
          if (end < 0) {
            i += 2;
            continue;
          }
          final body = s.substring(i + 2, end);
          final parts = body.split(RegExp(r'[\^/#]'));
          if (parts.length == 2) {
            final a = parts[0].trim(), b = parts[1].trim();
            out.write(b.isEmpty ? a : a.isEmpty ? b : '$a/$b');
          } else {
            out.write(body);
          }
          i = end + 1;
          continue;
        case 'f':
        case 'F':
        case 'H':
        case 'h':
        case 'C':
        case 'c':
        case 'T':
        case 't':
        case 'Q':
        case 'q':
        case 'W':
        case 'w':
        case 'A':
        case 'a':
        case 'p':
          final end = s.indexOf(';', i + 2);
          i = end < 0 ? s.length : end + 1;
          continue;
        default:
          // Bilinmeyen kaçış: ters eğik çizgiyi at
          i += 1;
          continue;
      }
    }
    if (ch == '{' || ch == '}') {
      i++;
      continue;
    }
    out.write(ch);
    i++;
  }
  return out.toString();
}
