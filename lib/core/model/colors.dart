import 'dart:math' as math;

/// AutoCAD Renk İndeksi (ACI) tablosu ve renk yardımcıları.
///
/// Renkler 0xAARRGGBB olarak tutulur. [kForeground] özel değeri, ACI 7'yi
/// (arka plana göre beyaz/siyah) temsil eder.
const int kForeground = 0x01000007;

const int aciByBlock = 0;
const int aciByLayer = 256;

final List<int> aciTable = _buildAciTable();

List<int> _buildAciTable() {
  final t = List<int>.filled(256, 0xFFFFFFFF);
  const base = [
    0xFF000000, // 0 (ByBlock - kullanılmaz)
    0xFFFF0000, // 1 kırmızı
    0xFFFFFF00, // 2 sarı
    0xFF00FF00, // 3 yeşil
    0xFF00FFFF, // 4 camgöbeği
    0xFF0000FF, // 5 mavi
    0xFFFF00FF, // 6 eflatun
    kForeground, // 7 beyaz/siyah
    0xFF808080, // 8
    0xFFC0C0C0, // 9
  ];
  for (var i = 0; i < base.length; i++) {
    t[i] = base[i];
  }
  // 10..249: 24 ton x 10 gölge
  const values = [1.0, 1.0, 0.65, 0.65, 0.5, 0.5, 0.3, 0.3, 0.15, 0.15];
  for (var i = 10; i < 250; i++) {
    final hue = ((i - 10) ~/ 10) * 15.0;
    final shade = i % 10;
    final sat = shade.isEven ? 1.0 : 0.5;
    t[i] = _hsv(hue, sat, values[shade]);
  }
  const grays = [0x33, 0x50, 0x69, 0x82, 0xBE, 0xFF];
  for (var i = 0; i < 6; i++) {
    final g = grays[i];
    t[250 + i] = 0xFF000000 | (g << 16) | (g << 8) | g;
  }
  return t;
}

int _hsv(double h, double s, double v) {
  final c = v * s;
  final hp = h / 60.0;
  final x = c * (1 - ((hp % 2) - 1).abs());
  double r = 0, g = 0, b = 0;
  if (hp < 1) {
    r = c; g = x;
  } else if (hp < 2) {
    r = x; g = c;
  } else if (hp < 3) {
    g = c; b = x;
  } else if (hp < 4) {
    g = x; b = c;
  } else if (hp < 5) {
    r = x; b = c;
  } else {
    r = c; b = x;
  }
  final m = v - c;
  int ch(double z) => ((z + m) * 255 + 1e-9).floor().clamp(0, 255);
  return 0xFF000000 | (ch(r) << 16) | (ch(g) << 8) | ch(b);
}

/// ACI indeksinden ARGB renk.
int aciToArgb(int aci) {
  final i = aci.abs();
  if (i <= 0 || i > 255) return kForeground;
  return aciTable[i];
}

/// Gerçek renk (DXF 420 kodu, 0xRRGGBB) -> ARGB
int trueColorToArgb(int rgb) => 0xFF000000 | (rgb & 0xFFFFFF);

/// Bir ARGB rengin arka plana göre nihai değeri.
int resolveForeground(int argb, bool darkBackground) {
  if (argb == kForeground) return darkBackground ? 0xFFFFFFFF : 0xFF000000;
  if (!darkBackground) {
    // Açık zeminde beyaz ve çok açık renkler görünmez olur: siyaha çevir.
    final r = (argb >> 16) & 0xFF, g = (argb >> 8) & 0xFF, b = argb & 0xFF;
    final lum = 0.299 * r + 0.587 * g + 0.114 * b;
    if (lum > 235) return 0xFF000000;
  } else {
    final r = (argb >> 16) & 0xFF, g = (argb >> 8) & 0xFF, b = argb & 0xFF;
    if (math.max(r, math.max(g, b)) < 20) return 0xFFFFFFFF;
  }
  return argb;
}
