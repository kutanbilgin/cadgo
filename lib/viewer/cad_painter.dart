import 'dart:math' as math;
import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:material_ui/material_ui.dart';

import '../core/geometry/geometry.dart';
import '../core/model/colors.dart';
import '../core/scene/scene.dart';

/// Düzenleyici katmanı: seçim vurgusu, önizleme, yakalama işareti.
class EditorOverlay {
  /// Seçim segmentleri (originX/Y'ye göre, x1,y1,x2,y2...)
  final Float32List? selection;
  final double selOx, selOy;
  final List<List<Vec2>> preview;
  final List<Vec2> marks;
  final Vec2? snap;
  final Vec2? cursor;
  final (Vec2, Vec2)? window;
  final bool crossing;
  const EditorOverlay({
    this.selection,
    this.selOx = 0,
    this.selOy = 0,
    this.preview = const [],
    this.marks = const [],
    this.snap,
    this.cursor,
    this.window,
    this.crossing = false,
  });
  static const empty = EditorOverlay();
}

const Color kAccent = Color(0xFF1ED6E6);

/// Görünüm durumu: dünya merkezi ve ölçek (piksel / dünya birimi).
class ViewTransform {
  double centerX;
  double centerY;
  double scale;
  ViewTransform(this.centerX, this.centerY, this.scale);

  ViewTransform copy() => ViewTransform(centerX, centerY, scale);

  /// Dünya -> ekran
  Offset toScreen(double x, double y, Size size) => Offset(
        (x - centerX) * scale + size.width / 2,
        size.height / 2 - (y - centerY) * scale,
      );

  /// Ekran -> dünya
  Vec2 toWorld(Offset p, Size size) => Vec2(
        (p.dx - size.width / 2) / scale + centerX,
        (size.height / 2 - p.dy) / scale + centerY,
      );

  /// Ekran noktası sabit kalacak şekilde yakınlaştır.
  void zoomAt(Offset focal, Size size, double factor) {
    final w = toWorld(focal, size);
    scale = (scale * factor).clamp(1e-12, 1e12);
    centerX = w.x - (focal.dx - size.width / 2) / scale;
    centerY = w.y + (focal.dy - size.height / 2) / scale;
  }

  void panBy(Offset delta) {
    centerX -= delta.dx / scale;
    centerY += delta.dy / scale;
  }
}

/// Metin paragraflarının önbelleği (en çok [capacity] öğe).
class ParagraphCache {
  final int capacity;
  final Map<TextItem, ui.Paragraph> _map = {};
  ParagraphCache([this.capacity = 4000]);

  static const double baseFont = 100.0;

  /// Yazı tipinin büyük harf yüksekliği / font boyutu oranı (yaklaşık).
  static const double capRatio = 0.70;

  ui.Paragraph get(TextItem t, int argb) {
    final cached = _map.remove(t);
    if (cached != null) {
      _map[t] = cached; // LRU: sona taşı
      return cached;
    }
    final style = ui.ParagraphStyle(
      fontSize: baseFont,
      height: 1.0 + 0.66 * (t.lineSpacing - 1) + 0.33,
      textAlign: t.hAnchor == 0
          ? TextAlign.left
          : t.hAnchor == 0.5
              ? TextAlign.center
              : TextAlign.right,
    );
    final b = ui.ParagraphBuilder(style)
      ..pushStyle(ui.TextStyle(color: Color(argb), fontSize: baseFont))
      ..addText(t.text);
    final p = b.build();
    // Yerel birim (yükseklik) -> paragraf birimi dönüşümü
    final unit = baseFont * capRatio;
    final width = t.wrapWidth > 0 ? t.wrapWidth * unit : double.infinity;
    p.layout(ui.ParagraphConstraints(width: width));
    if (width == double.infinity) {
      p.layout(ui.ParagraphConstraints(width: p.maxIntrinsicWidth + 1));
    }
    _map[t] = p;
    if (_map.length > capacity) {
      _map.remove(_map.keys.first);
    }
    return p;
  }

  void clear() => _map.clear();
}

class CadPainter extends CustomPainter {
  final Scene scene;
  final ViewTransform view;
  final List<bool> keyVisible;
  final bool dark;
  final ParagraphCache paragraphs;
  final Map<FillItem, ui.Path> pathCache;
  final int repaintToken;
  final EditorOverlay overlay;
  final bool grid;

  CadPainter({
    required this.scene,
    required this.view,
    required this.keyVisible,
    required this.dark,
    required this.paragraphs,
    required this.pathCache,
    required this.repaintToken,
    this.overlay = EditorOverlay.empty,
    this.grid = false,
  });

  int _c(int argb) => resolveForeground(argb, dark);

  @override
  void paint(Canvas canvas, Size size) {
    canvas.drawRect(Offset.zero & size,
        Paint()..color = dark ? const Color(0xFF0D141B) : const Color(0xFFFFFFFF));
    if (grid) _paintGrid(canvas, size);

    final s = view.scale;
    if (!s.isFinite || s <= 0) return;
    // Görünür dünya penceresi
    final halfW = size.width / 2 / s, halfH = size.height / 2 / s;
    final vx0 = view.centerX - halfW, vx1 = view.centerX + halfW;
    final vy0 = view.centerY - halfH, vy1 = view.centerY + halfH;
    final pixel = 1 / s; // bir pikselin dünya boyu

    final linePaint = Paint()
      ..style = PaintingStyle.stroke
      ..strokeWidth = 0 // ince çizgi (hairline): her ölçekte 1 piksel
      ..isAntiAlias = true;

    // 1) Dolgular (çizgilerin altında)
    final fillPaint = Paint()..style = PaintingStyle.fill;
    for (final f in scene.fills) {
      if (!keyVisible[f.key]) continue;
      final bb = f.bbox;
      if (!bb.intersects(vx0, vy0, vx1, vy1)) continue;
      final small = bb.width < pixel && bb.height < pixel;
      fillPaint.color = Color(_c(f.color)).withValues(alpha: f.alpha);
      if (small) continue;
      final path = pathCache[f] ??= _buildPath(f);
      canvas.save();
      _applyBatchTransform(canvas, size, f.originX, f.originY);
      canvas.drawPath(path, fillPaint);
      canvas.restore();
    }

    // 2) Çizgiler
    for (final b in scene.lines) {
      if (!keyVisible[b.key]) continue;
      final bb = b.bbox;
      if (!bb.intersects(vx0, vy0, vx1, vy1)) continue;
      linePaint.color = Color(_c(b.color));
      canvas.save();
      _applyBatchTransform(canvas, size, b.originX, b.originY);
      canvas.drawPath(_linePaths[b] ??= segmentsPath(b.segments), linePaint);
      canvas.restore();
    }

    // 3) Noktalar
    final pointPaint = Paint()
      ..strokeWidth = 3
      ..strokeCap = StrokeCap.round;
    for (final p in scene.points) {
      if (!keyVisible[p.key]) continue;
      if (!p.bbox.intersects(vx0, vy0, vx1, vy1)) continue;
      pointPaint.color = Color(_c(p.color));
      final pts = <Offset>[];
      for (var i = 0; i + 1 < p.points.length; i += 2) {
        pts.add(view.toScreen(p.originX + p.points[i], p.originY + p.points[i + 1], size));
      }
      canvas.drawPoints(ui.PointMode.points, pts, pointPaint);
    }

    // 4) Metinler
    _paintTexts(canvas, size, vx0, vy0, vx1, vy1);

    // 5) Üst katman (ölçüm vb.)
    _paintOverlay(canvas, size);
  }

  void _paintGrid(Canvas canvas, Size size) {
    final s = view.scale;
    // 1-2-5 dizisinde, en az 18 piksel aralıklı adım
    final raw = 18 / s;
    final mag = math.pow(10, (math.log(raw) / math.ln10).floor()).toDouble();
    var step = mag;
    for (final m in [1.0, 2.0, 5.0, 10.0]) {
      if (mag * m >= raw) {
        step = mag * m;
        break;
      }
    }
    final major = step * 5;
    final tl = view.toWorld(Offset.zero, size);
    final br = view.toWorld(Offset(size.width, size.height), size);
    final minor = Paint()
      ..color = dark ? const Color(0x14FFFFFF) : const Color(0x12000000)
      ..strokeWidth = 1;
    final majorP = Paint()
      ..color = dark ? const Color(0x26FFFFFF) : const Color(0x22000000)
      ..strokeWidth = 1;
    final axis = Paint()
      ..color = kAccent.withValues(alpha: 0.35)
      ..strokeWidth = 1;
    final pts = <Offset>[], ptsMajor = <Offset>[];
    for (var x = (tl.x / step).floorToDouble() * step; x <= br.x; x += step) {
      final sx = view.toScreen(x, 0, size).dx;
      final isMajor = ((x / major).roundToDouble() * major - x).abs() < step * 0.01;
      (isMajor ? ptsMajor : pts)
        ..add(Offset(sx, 0))
        ..add(Offset(sx, size.height));
    }
    for (var y = (br.y / step).floorToDouble() * step; y <= tl.y; y += step) {
      final sy = view.toScreen(0, y, size).dy;
      final isMajor = ((y / major).roundToDouble() * major - y).abs() < step * 0.01;
      (isMajor ? ptsMajor : pts)
        ..add(Offset(0, sy))
        ..add(Offset(size.width, sy));
    }
    canvas.drawPoints(ui.PointMode.lines, pts, minor);
    canvas.drawPoints(ui.PointMode.lines, ptsMajor, majorP);
    final o = view.toScreen(0, 0, size);
    canvas.drawLine(Offset(o.dx, 0), Offset(o.dx, size.height), axis);
    canvas.drawLine(Offset(0, o.dy), Offset(size.width, o.dy), axis);
  }

  void _paintOverlay(Canvas canvas, Size size) {
    final ov = overlay;
    final sel = ov.selection;
    if (sel != null && sel.isNotEmpty) {
      final glow = Paint()
        ..color = kAccent.withValues(alpha: 0.28)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 6 / view.scale
        ..strokeCap = StrokeCap.round;
      final line = Paint()
        ..color = kAccent
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.8 / view.scale;
      canvas.save();
      _applyBatchTransform(canvas, size, ov.selOx, ov.selOy);
      final selPath = segmentsPath(sel);
      canvas.drawPath(selPath, glow);
      canvas.drawPath(selPath, line);
      canvas.restore();
    }
    final w = ov.window;
    if (w != null) {
      final r = Rect.fromPoints(view.toScreen(w.$1.x, w.$1.y, size), view.toScreen(w.$2.x, w.$2.y, size));
      final c = ov.crossing ? const Color(0xFF19C37D) : kAccent;
      canvas.drawRect(r, Paint()..color = c.withValues(alpha: 0.12));
      canvas.drawRect(
          r,
          Paint()
            ..color = c
            ..style = PaintingStyle.stroke
            ..strokeWidth = 1.2);
    }
    if (ov.preview.isNotEmpty) {
      final p = Paint()
        ..color = kAccent
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.6;
      for (final pl in ov.preview) {
        if (pl.length < 2) continue;
        canvas.drawPoints(ui.PointMode.polygon, [for (final v in pl) view.toScreen(v.x, v.y, size)], p);
      }
    }
    final markPaint = Paint()..color = kAccent;
    for (final m in ov.marks) {
      final o = view.toScreen(m.x, m.y, size);
      canvas.drawRect(Rect.fromCenter(center: o, width: 7, height: 7), markPaint);
    }
    final c = ov.cursor;
    if (c != null) {
      final o = view.toScreen(c.x, c.y, size);
      final p = Paint()
        ..color = kAccent.withValues(alpha: 0.8)
        ..strokeWidth = 1;
      canvas.drawLine(Offset(o.dx - 22, o.dy), Offset(o.dx + 22, o.dy), p);
      canvas.drawLine(Offset(o.dx, o.dy - 22), Offset(o.dx, o.dy + 22), p);
    }
    final sn = ov.snap;
    if (sn != null) {
      final o = view.toScreen(sn.x, sn.y, size);
      canvas.drawRect(
          Rect.fromCenter(center: o, width: 14, height: 14),
          Paint()
            ..color = const Color(0xFFFFB547)
            ..style = PaintingStyle.stroke
            ..strokeWidth = 2);
    }
  }

  void _applyBatchTransform(Canvas canvas, Size size, double ox, double oy) {
    final o = view.toScreen(ox, oy, size);
    canvas.translate(o.dx, o.dy);
    canvas.scale(view.scale, -view.scale);
  }

  ui.Path _buildPath(FillItem f) {
    final path = ui.Path()..fillType = ui.PathFillType.evenOdd;
    for (final r in f.rings) {
      if (r.length < 6) continue;
      path.moveTo(r[0], r[1]);
      for (var i = 2; i + 1 < r.length; i += 2) {
        path.lineTo(r[i], r[i + 1]);
      }
      path.close();
    }
    return path;
  }

  void _paintTexts(Canvas canvas, Size size, double vx0, double vy0, double vx1, double vy1) {
    final s = view.scale;
    final greek = Paint()..style = PaintingStyle.fill;
    var drawn = 0;
    for (final t in scene.texts) {
      if (!keyVisible[t.key]) continue;
      if (!t.bbox.intersects(vx0, vy0, vx1, vy1)) continue;
      final px = t.worldHeight * s; // ekrandaki metin yüksekliği
      if (px < 1.2) continue; // okunamayacak kadar küçük
      final color = _c(t.color);
      if (px < 4 || drawn > 6000) {
        // Çok küçük metin: yerine ince bir çubuk çiz ("greeking")
        final bb = t.bbox;
        final a = view.toScreen(bb.minX, bb.minY, size);
        final b = view.toScreen(bb.maxX, bb.maxY, size);
        greek.color = Color(color).withValues(alpha: 0.35);
        final r = Rect.fromPoints(a, b);
        canvas.drawRect(
            Rect.fromCenter(center: r.center, width: r.width * 0.8, height: math.max(1, px * 0.6)),
            greek);
        continue;
      }
      drawn++;
      final para = paragraphs.get(t, color);
      final unit = ParagraphCache.baseFont * ParagraphCache.capRatio;
      final pw = para.width;
      final ph = para.height;
      final metrics = para.computeLineMetrics();
      final baseline = metrics.isNotEmpty ? metrics.first.baseline : ph * 0.8;
      final lastBaseline = metrics.isNotEmpty ? metrics.last.baseline : ph * 0.8;
      // Paragraf koordinatlarında bağlantı noktası (ax, ay)
      double ax, ay;
      final textW = t.wrapWidth > 0 ? para.longestLine : pw;
      final xOffsetInBox = t.wrapWidth > 0
          ? (t.hAnchor == 0 ? 0.0 : t.hAnchor == 0.5 ? (pw - textW) / 2 : pw - textW)
          : 0.0;
      ax = t.wrapWidth > 0 ? t.hAnchor * pw : xOffsetInBox + t.hAnchor * textW;
      final cap = unit; // büyük harf yüksekliği (paragraf birimi)
      switch (t.vMode) {
        case TextVMode.baseline:
          ay = baseline;
          break;
        case TextVMode.bottom:
          ay = baseline + (metrics.isNotEmpty ? metrics.first.descent * 0.6 : 0);
          break;
        case TextVMode.middle:
          ay = baseline - cap / 2;
          break;
        case TextVMode.top:
          ay = baseline - cap;
          break;
        case TextVMode.blockTop:
          ay = baseline - cap;
          break;
        case TextVMode.blockMiddle:
          ay = ((baseline - cap) + lastBaseline) / 2;
          break;
        case TextVMode.blockBottom:
          ay = lastBaseline;
          break;
      }
      canvas.save();
      // Dünya -> ekran dönüşümü ile metnin yerel tabanını birleştir
      final m = t.basis;
      final o = view.toScreen(m.e, m.f, size);
      final mat = Float64List(16);
      // yerel (u,v) -> ekran: x = o.x + s*(a*u + c*v), y = o.y - s*(b*u + d*v)
      // paragraf (px,py) -> yerel: u = (px-ax)/unit * fitScale, v = -(py-ay)/unit
      final fitScale = t.fitWidth > 0 && textW > 0 ? (t.fitWidth * unit) / textW : 1.0;
      final k = s / unit;
      final ma = m.a * fitScale * k, mb = -m.b * fitScale * k;
      final mc = -m.c * k, md = m.d * k;
      mat[0] = ma;
      mat[1] = mb;
      mat[4] = mc;
      mat[5] = md;
      mat[10] = 1;
      mat[15] = 1;
      mat[12] = o.dx - (ma * ax + mc * ay);
      mat[13] = o.dy - (mb * ax + md * ay);
      canvas.transform(mat);
      canvas.drawParagraph(para, Offset.zero);
      canvas.restore();
    }
  }

  @override
  bool shouldRepaint(covariant CadPainter old) => true;
}

/// Çizgi grubu başına önbelleğe alınan yol (grup nesnesi yaşadıkça tutulur).
final Expando<ui.Path> _linePaths = Expando<ui.Path>('cizgi-yolu');

/// (x1, y1, x2, y2) dizisinden tek bir yol üretir. Impeller'da
/// drawRawPoints(lines) her parçayı ayrı çizim nesnesine çevirir; büyük
/// çizimlerde hem yavaştır hem de bazı cihazlarda çökmeye yol açmıştır.
/// Sonlu olmayan değerler atlanır.
ui.Path segmentsPath(List<double> s) {
  final path = ui.Path();
  double px = double.nan, py = double.nan;
  for (var i = 0; i + 3 < s.length; i += 4) {
    final x1 = s[i], y1 = s[i + 1], x2 = s[i + 2], y2 = s[i + 3];
    if (!(x1.isFinite && y1.isFinite && x2.isFinite && y2.isFinite)) continue;
    if (x1 != px || y1 != py) path.moveTo(x1, y1);
    path.lineTo(x2, y2);
    px = x2;
    py = y2;
  }
  return path;
}
