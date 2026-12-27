import 'dart:math' as math;
import 'dart:typed_data';

import '../geometry/curves.dart';
import '../geometry/geometry.dart';
import '../model/colors.dart';
import '../model/document.dart';
import '../model/entities.dart';
import 'mtext.dart';
import 'scene.dart';

/// Büyüyebilen double tamponu.
class _DBuf {
  Float64List data = Float64List(64);
  int length = 0;

  void add2(double a, double b) {
    if (length + 2 > data.length) _grow(length + 2);
    data[length++] = a;
    data[length++] = b;
  }

  void add4(double a, double b, double c, double d) {
    if (length + 4 > data.length) _grow(length + 4);
    data[length++] = a;
    data[length++] = b;
    data[length++] = c;
    data[length++] = d;
  }

  void _grow(int need) {
    var n = data.length * 2;
    while (n < need) {
      n *= 2;
    }
    final nd = Float64List(n);
    nd.setRange(0, length, data);
    data = nd;
  }
}

/// Blok açma sırasında devralınan bağlam.
class _Ctx {
  final Mat2D m;
  final String layer; // "0" katmanındaki nesnelerin devraldığı katman
  final int blockColor; // BLOĞA GÖRE renk
  final String blockLinetype;
  final List<int> keyLayers; // görünürlük zinciri
  final int depth;
  const _Ctx(this.m, this.layer, this.blockColor, this.blockLinetype,
      this.keyLayers, this.depth);
}

class _FillRaw {
  final int color;
  final int key;
  final List<List<double>> rings; // dünya koordinatları x,y,x,y...
  final double alpha;
  _FillRaw(this.color, this.key, this.rings, this.alpha);
}

class _XLineRaw {
  final int color, key;
  final Vec2 base, dir;
  final bool ray;
  _XLineRaw(this.color, this.key, this.base, this.dir, this.ray);
}

/// [CadDocument] modelini çizilebilir [Scene]'e dönüştürür.
class SceneBuilder {
  final CadDocument doc;
  final List<SceneLayer> _layers = [];
  final Map<String, int> _layerIndex = {};
  final List<List<int>> _keys = [];
  final Map<String, int> _keyIndex = {};

  /// (anahtar<<32 | renk) -> segment tamponu
  final Map<int, _DBuf> _lineBufs = {};
  final Map<int, _DBuf> _pointBufs = {};
  final List<_FillRaw> _fills = [];
  final List<TextItem> _texts = [];
  final List<_XLineRaw> _xlines = [];
  final BBox _ext = BBox();

  late double _tol; // dünya birimi kiriş toleransı
  int _segmentTotal = 0;
  static const int _maxDepth = 24;
  static const int _segmentBudget = 25000000;

  SceneBuilder(this.doc);

  static Scene build(CadDocument doc) => SceneBuilder(doc)._build();

  Scene _build() {
    for (final l in doc.layers.values) {
      _layerIdx(l.name);
    }
    final est = _estimateExtents();
    final diag = est.isEmpty ? 1000.0 : math.max(est.diagonal, 1e-6);
    _tol = diag * 2e-5;

    for (final e in doc.entities) {
      _emitEntity(e, _Ctx(Mat2D.identity, '0', kForeground, 'CONTINUOUS', const [], 0));
    }
    return _finish();
  }

  // -------------------------------------------------------- yardımcılar
  int _layerIdx(String name) {
    final key = name.toUpperCase();
    final idx = _layerIndex[key];
    if (idx != null) return idx;
    final l = doc.layer(name);
    _layers.add(SceneLayer(l.name, l.argb, l.on, l.frozen));
    _layerIndex[key] = _layers.length - 1;
    return _layers.length - 1;
  }

  int _keyFor(List<int> layers) {
    final sorted = layers.toSet().toList()..sort();
    final s = sorted.join(',');
    final idx = _keyIndex[s];
    if (idx != null) return idx;
    _keys.add(sorted);
    _keyIndex[s] = _keys.length - 1;
    return _keys.length - 1;
  }

  BBox _estimateExtents() {
    final b = BBox();
    if (doc.extMin != null && doc.extMax != null) {
      final w = doc.extMax!.x - doc.extMin!.x;
      if (w > 0 && w < 1e12) {
        b.add(doc.extMin!.x, doc.extMin!.y);
        b.add(doc.extMax!.x, doc.extMax!.y);
        return b;
      }
    }
    var n = 0;
    for (final e in doc.entities) {
      if (++n > 200000) break;
      if (e is LineEntity) {
        b.add(e.start.x, e.start.y);
        b.add(e.end.x, e.end.y);
      } else if (e is CircleEntity) {
        b.add(e.center.x - e.radius, e.center.y - e.radius);
        b.add(e.center.x + e.radius, e.center.y + e.radius);
      } else if (e is ArcEntity) {
        b.add(e.center.x - e.radius, e.center.y - e.radius);
        b.add(e.center.x + e.radius, e.center.y + e.radius);
      } else if (e is PolylineEntity) {
        for (final v in e.vertices) {
          b.add(v.p.x, v.p.y);
        }
      } else if (e is InsertEntity) {
        b.add(e.insert.x, e.insert.y);
      } else if (e is TextEntity) {
        b.add(e.insert.x, e.insert.y);
      }
    }
    return b;
  }

  String _effLayer(Entity e, _Ctx ctx) =>
      (e.layer == '0' && ctx.depth > 0) ? ctx.layer : e.layer;

  int _resolveColor(Entity e, _Ctx ctx, String effLayer) {
    if (e.trueColor != null) return trueColorToArgb(e.trueColor!);
    final aci = e.aci;
    if (aci == aciByBlock) return ctx.blockColor;
    if (aci == aciByLayer || aci < 0 || aci > 256) {
      return doc.layer(effLayer).argb;
    }
    return aciToArgb(aci);
  }

  List<double>? _resolvePattern(Entity e, _Ctx ctx, String effLayer) {
    var name = e.linetype;
    final upper = name.toUpperCase();
    if (upper == 'BYLAYER') {
      name = doc.layer(effLayer).linetype;
    } else if (upper == 'BYBLOCK') {
      name = ctx.blockLinetype;
    }
    final lt = doc.linetype(name);
    if (lt == null || lt.isContinuous) return null;
    final scale = doc.ltScale * e.linetypeScale;
    if (scale <= 0) return null;
    return [for (final p in lt.pattern) p * scale];
  }

  // ----------------------------------------------------- çıktı üretimi
  int _bufKey(int key, int color) => (key << 32) | (color & 0xFFFFFFFF);

  /// Dünya koordinatlarında çoklu çizgi ekler (isteğe bağlı kesikli).
  void _emitPolyline(List<Vec2> pts, Mat2D m, int color, int key,
      List<double>? pattern, {bool closed = false}) {
    if (pts.length < 2) return;
    if (_segmentTotal > _segmentBudget) return;
    final buf = _lineBufs[_bufKey(key, color)] ??= _DBuf();
    final n = pts.length;
    final world = List<double>.filled((closed ? n + 1 : n) * 2, 0);
    for (var i = 0; i < n; i++) {
      final p = pts[i];
      world[i * 2] = m.tx(p.x, p.y);
      world[i * 2 + 1] = m.ty(p.x, p.y);
    }
    if (closed) {
      world[n * 2] = world[0];
      world[n * 2 + 1] = world[1];
    }
    final count = world.length ~/ 2;
    for (var i = 0; i < count; i++) {
      _ext.add(world[i * 2], world[i * 2 + 1]);
    }
    if (pattern != null && _emitDashed(world, pattern, buf)) return;
    for (var i = 0; i + 1 < count; i++) {
      buf.add4(world[i * 2], world[i * 2 + 1], world[i * 2 + 2], world[i * 2 + 3]);
    }
    _segmentTotal += count - 1;
  }

  /// Kesikli çizgi üretir. Çok fazla parça çıkacaksa false döner (düz çizilir).
  bool _emitDashed(List<double> w, List<double> pattern, _DBuf buf) {
    var total = 0.0;
    for (final p in pattern) {
      total += p.abs();
    }
    if (total <= 0) return false;
    var len = 0.0;
    final count = w.length ~/ 2;
    for (var i = 0; i + 1 < count; i++) {
      final dx = w[i * 2 + 2] - w[i * 2], dy = w[i * 2 + 3] - w[i * 2 + 1];
      len += math.sqrt(dx * dx + dy * dy);
    }
    if (len / total > 2000) return false; // desen ekranda zaten görünmez
    if (len < total * 0.5) return false;
    var pi = 0; // desen indeksi
    var remain = pattern[0].abs();
    var on = pattern[0] >= 0;
    final dotLen = total * 0.002;
    for (var i = 0; i + 1 < count; i++) {
      var x0 = w[i * 2], y0 = w[i * 2 + 1];
      final x1 = w[i * 2 + 2], y1 = w[i * 2 + 3];
      var segLen = math.sqrt((x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0));
      if (segLen == 0) continue;
      final ux = (x1 - x0) / segLen, uy = (y1 - y0) / segLen;
      while (segLen > 0) {
        final step = math.min(segLen, remain);
        final nx = x0 + ux * step, ny = y0 + uy * step;
        if (on) {
          if (pattern[pi] == 0) {
            buf.add4(x0, y0, x0 + ux * dotLen, y0 + uy * dotLen);
          } else {
            buf.add4(x0, y0, nx, ny);
          }
          _segmentTotal++;
        }
        x0 = nx;
        y0 = ny;
        segLen -= step;
        remain -= step;
        if (remain <= 1e-12) {
          pi = (pi + 1) % pattern.length;
          remain = pattern[pi].abs();
          on = pattern[pi] >= 0;
          if (pattern[pi] == 0) {
            // nokta: anlık çiz
            buf.add4(x0, y0, x0 + ux * dotLen, y0 + uy * dotLen);
            _segmentTotal++;
            pi = (pi + 1) % pattern.length;
            remain = pattern[pi].abs();
            on = pattern[pi] >= 0;
          }
        }
      }
    }
    return true;
  }

  void _emitPoint(Vec2 p, Mat2D m, int color, int key) {
    final buf = _pointBufs[_bufKey(key, color)] ??= _DBuf();
    final x = m.tx(p.x, p.y), y = m.ty(p.x, p.y);
    buf.add2(x, y);
    _ext.add(x, y);
  }

  void _emitFill(List<List<Vec2>> rings, Mat2D m, int color, int key,
      [double alpha = 1]) {
    final out = <List<double>>[];
    for (final r in rings) {
      if (r.length < 3) continue;
      final w = List<double>.filled(r.length * 2, 0);
      for (var i = 0; i < r.length; i++) {
        final x = m.tx(r[i].x, r[i].y), y = m.ty(r[i].x, r[i].y);
        w[i * 2] = x;
        w[i * 2 + 1] = y;
        _ext.add(x, y);
      }
      out.add(w);
    }
    if (out.isNotEmpty) _fills.add(_FillRaw(color, key, out, alpha));
  }

  // ------------------------------------------------------ nesne çizimi
  void _emitEntity(Entity e, _Ctx ctx) {
    if (e.invisible) return;
    if (e is UnsupportedEntity) return;
    final effLayer = _effLayer(e, ctx);
    final li = _layerIdx(effLayer);
    final keyLayers = [...ctx.keyLayers, li];
    final key = _keyFor(keyLayers);
    final color = _resolveColor(e, ctx, effLayer);
    var m = ctx.m;
    if (!e.extrusion.isDefaultExtrusion && _usesOcs(e)) {
      m = m.multiply(Mat2D.ocs(e.extrusion));
    }
    final scale = m.scaleFactor;
    final tol = scale > 0 ? _tol / scale : _tol;

    if (e is LineEntity) {
      _emitPolyline([e.start, e.end], ctx.m, color, key, _resolvePattern(e, ctx, effLayer));
    } else if (e is CircleEntity) {
      _emitPolyline(circlePoints(e.center, e.radius, tol), m, color, key,
          _resolvePattern(e, ctx, effLayer));
    } else if (e is ArcEntity) {
      _emitPolyline(arcPoints(e.center, e.radius, e.startAngle, e.endAngle, tol), m,
          color, key, _resolvePattern(e, ctx, effLayer));
    } else if (e is EllipseEntity) {
      _emitPolyline(
          ellipsePoints(e.center, e.majorAxis, e.ratio, e.startParam, e.endParam, tol),
          ctx.m,
          color,
          key,
          _resolvePattern(e, ctx, effLayer));
    } else if (e is PolylineEntity) {
      _emitPolylineEntity(e, ctx, m, color, key, effLayer, tol);
    } else if (e is SplineEntity) {
      List<Vec2> pts;
      if (e.controlPoints.length >= 2) {
        pts = nurbsPoints(e.degree, e.knots, e.controlPoints, e.weights, tol, 0);
      } else {
        pts = fitPointsCurve(e.fitPoints, e.closed);
      }
      _emitPolyline(pts, ctx.m, color, key, _resolvePattern(e, ctx, effLayer));
    } else if (e is PointEntity) {
      _emitPoint(e.position, m, color, key);
    } else if (e is SolidEntity) {
      final c = e.corners;
      if (e.filled) {
        final m2 = e.extrusion.isDefaultExtrusion ? ctx.m : m;
        _emitFill([
          [c[0], c[1], c[3], c[2]]
        ], m2, color, key);
      } else {
        _emitPolyline([c[0], c[1], c[2], c[3]], ctx.m, color, key, null, closed: true);
      }
    } else if (e is TextEntity) {
      _emitText(e, m, color, key);
    } else if (e is MTextEntity) {
      _emitMText(e, ctx.m, color, key);
    } else if (e is InsertEntity) {
      _emitInsert(e, ctx, m, color, effLayer, keyLayers);
    } else if (e is DimensionEntity) {
      final b = doc.block(e.blockName);
      if (b != null) {
        _emitBlockContents(b, ctx, Mat2D.identity, color, effLayer, keyLayers, e);
      }
    } else if (e is LeaderEntity) {
      _emitLeader(e, ctx.m, color, key, tol);
    } else if (e is XLineEntity) {
      final b = ctx.m.apply(e.base);
      final d = ctx.m.applyVector(e.direction).normalized();
      _xlines.add(_XLineRaw(color, key, b, d, e.ray));
    } else if (e is HatchEntity) {
      _emitHatch(e, ctx, m, color, key);
    } else if (e is ImageEntity) {
      if (!e.wipeout) {
        _emitPolyline(e.boundary, ctx.m, color, key, null);
      }
    }
  }

  bool _usesOcs(Entity e) =>
      e is CircleEntity ||
      e is ArcEntity ||
      (e is PolylineEntity && !e.is3d) ||
      e is TextEntity ||
      e is InsertEntity ||
      e is SolidEntity ||
      e is HatchEntity ||
      e is PointEntity;

  void _emitPolylineEntity(PolylineEntity e, _Ctx ctx, Mat2D m, int color, int key,
      String effLayer, double tol) {
    final mm = e.is3d ? ctx.m : m;
    if (e.meshM > 0 && e.meshN > 0) {
      final mc = e.meshM, nc = e.meshN;
      if (e.vertices.length < mc * nc) return;
      Vec2 v(int i, int j) => e.vertices[i * nc + j].p;
      for (var i = 0; i < mc; i++) {
        _emitPolyline([for (var j = 0; j < nc; j++) v(i, j)], mm, color, key, null,
            closed: e.meshClosedN);
      }
      for (var j = 0; j < nc; j++) {
        _emitPolyline([for (var i = 0; i < mc; i++) v(i, j)], mm, color, key, null,
            closed: e.meshClosedM);
      }
      return;
    }
    if (e.faces.isNotEmpty) {
      for (final f in e.faces) {
        for (var k = 0; k < f.length; k++) {
          final a = f[k], b = f[(k + 1) % f.length];
          if (a < 0) continue; // gizli kenar
          final ia = a.abs() - 1, ib = b.abs() - 1;
          if (ia < 0 || ib < 0 || ia >= e.vertices.length || ib >= e.vertices.length) {
            continue;
          }
          _emitPolyline([e.vertices[ia].p, e.vertices[ib].p], mm, color, key, null);
        }
      }
      return;
    }
    final vs = e.vertices;
    if (vs.isEmpty) return;
    if (vs.length == 1) {
      _emitPoint(vs[0].p, mm, color, key);
      return;
    }
    final pts = <Vec2>[vs[0].p];
    final segCount = e.closed ? vs.length : vs.length - 1;
    for (var i = 0; i < segCount; i++) {
      final a = vs[i], b = vs[(i + 1) % vs.length];
      bulgeArc(a.p, b.p, e.is3d ? 0 : a.bulge, tol, pts);
    }
    // Kalın polyline: dolgu olarak çiz
    final hasWidth = !e.is3d &&
        (e.constantWidth > 0 || vs.any((v) => v.startWidth > 0 || v.endWidth > 0));
    if (hasWidth) {
      _emitWidePolyline(e, mm, color, key, tol);
      return;
    }
    _emitPolyline(pts, mm, color, key, _resolvePattern(e, ctx, effLayer));
  }

  void _emitWidePolyline(PolylineEntity e, Mat2D m, int color, int key, double tol) {
    final vs = e.vertices;
    final segCount = e.closed ? vs.length : vs.length - 1;
    final rings = <List<Vec2>>[];
    for (var i = 0; i < segCount; i++) {
      final a = vs[i], b = vs[(i + 1) % vs.length];
      var w0 = e.constantWidth > 0 ? e.constantWidth : a.startWidth;
      var w1 = e.constantWidth > 0 ? e.constantWidth : a.endWidth;
      final sub = <Vec2>[a.p];
      bulgeArc(a.p, b.p, a.bulge, tol, sub);
      // Alt parça uzunlukları
      double total = 0;
      for (var k = 1; k < sub.length; k++) {
        total += sub[k].distanceTo(sub[k - 1]);
      }
      if (total == 0) continue;
      if (w0 == 0 && w1 == 0) {
        _emitPolyline(sub, m, color, key, null);
        continue;
      }
      var acc = 0.0;
      final left = <Vec2>[], right = <Vec2>[];
      for (var k = 0; k < sub.length; k++) {
        final t = acc / total;
        final w = (w0 + (w1 - w0) * t) / 2;
        Vec2 dir;
        if (k < sub.length - 1) {
          dir = (sub[k + 1] - sub[k]).normalized();
        } else {
          dir = (sub[k] - sub[k - 1]).normalized();
        }
        if (k > 0 && k < sub.length - 1) {
          final d0 = (sub[k] - sub[k - 1]).normalized();
          dir = (d0 + dir).normalized();
        }
        final n = dir.perp * w;
        left.add(sub[k] + n);
        right.add(sub[k] - n);
        if (k < sub.length - 1) acc += sub[k + 1].distanceTo(sub[k]);
      }
      rings.add([...left, ...right.reversed]);
    }
    // Her parça ayrı dolgu (birleşik çift-tek kural delik açmasın diye)
    for (final r in rings) {
      _emitFill([r], m, color, key);
    }
  }

  void _emitInsert(InsertEntity e, _Ctx ctx, Mat2D ocsM, int color, String effLayer,
      List<int> keyLayers) {
    // Öznitelikler (ATTRIB) üst koordinat sisteminde konumlanır
    for (final a in e.attributes) {
      _emitEntity(a, ctx);
    }
    final b = doc.block(e.blockName);
    if (b == null || b.isXref) return;
    if (ctx.depth >= _maxDepth) return;
    final rows = math.min(e.rows, 1000), cols = math.min(e.columns, 1000);
    for (var r = 0; r < rows; r++) {
      for (var c = 0; c < cols; c++) {
        final offs = Vec2(c * e.columnSpacing, r * e.rowSpacing);
        final rot = Mat2D.rotation(e.rotation);
        final off = rot.applyVector(offs);
        final local = Mat2D.translation(e.insert.x + off.x, e.insert.y + off.y)
            .multiply(rot)
            .multiply(Mat2D.scaling(e.scaleX, e.scaleY))
            .multiply(Mat2D.translation(-b.basePoint.x, -b.basePoint.y));
        final full = ocsM.multiply(local);
        _emitBlockContents(b, ctx, full, color, effLayer, keyLayers, e, absolute: true);
      }
    }
  }

  void _emitBlockContents(Block b, _Ctx ctx, Mat2D m, int color, String effLayer,
      List<int> keyLayers, Entity owner,
      {bool absolute = false}) {
    if (ctx.depth >= _maxDepth) return;
    var lt = owner.linetype;
    if (lt.toUpperCase() == 'BYLAYER') lt = doc.layer(effLayer).linetype;
    if (lt.toUpperCase() == 'BYBLOCK') lt = ctx.blockLinetype;
    final mm = absolute ? m : ctx.m.multiply(m);
    final child = _Ctx(mm, effLayer, color, lt, keyLayers, ctx.depth + 1);
    for (final ce in b.entities) {
      _emitEntity(ce, child);
    }
  }

  void _emitLeader(LeaderEntity e, Mat2D m, int color, int key, double tol) {
    if (e.vertices.length < 2) return;
    final pts = e.spline ? fitPointsCurve(e.vertices, false) : e.vertices;
    _emitPolyline(pts, m, color, key, null);
    if (e.arrow) {
      final p0 = e.vertices[0], p1 = e.vertices[1];
      final len = p0.distanceTo(p1);
      if (len <= 0) return;
      final size = math.min(len * 0.3, _tol * 2000);
      final dir = (p1 - p0).normalized();
      final base = p0 + dir * size;
      final n = dir.perp * (size / 6);
      _emitFill([
        [p0, base + n, base - n]
      ], m, color, key);
    }
  }

  // ------------------------------------------------------------- METİN
  void _emitText(TextEntity e, Mat2D m, int color, int key) {
    if (e.text.trim().isEmpty || e.height <= 0) return;
    var h = e.height;
    final wf = e.widthFactor <= 0 ? 1.0 : e.widthFactor;
    var origin = e.insert;
    var rot = e.rotation;
    double hAnchor = 0;
    var vMode = TextVMode.baseline;
    double fitWidth = 0;
    final align = e.hAlign;
    final useAlign = (align != TextHAlign.left || e.vAlign != TextVAlign.baseline) &&
        e.alignPoint != null;
    if (useAlign) {
      origin = e.alignPoint!;
      switch (align) {
        case TextHAlign.center:
          hAnchor = 0.5;
          break;
        case TextHAlign.right:
          hAnchor = 1;
          break;
        case TextHAlign.middle:
          hAnchor = 0.5;
          vMode = TextVMode.middle;
          break;
        case TextHAlign.aligned:
        case TextHAlign.fit:
          // insert -> alignPoint arasına sığdır
          final d = e.alignPoint! - e.insert;
          final dist = d.length;
          if (dist > 0) {
            origin = e.insert;
            rot = d.angle;
            fitWidth = dist / h;
          }
          break;
        case TextHAlign.left:
          break;
      }
      if (align != TextHAlign.middle) {
        switch (e.vAlign) {
          case TextVAlign.bottom:
            vMode = TextVMode.bottom;
            break;
          case TextVAlign.middle:
            vMode = TextVMode.middle;
            break;
          case TextVAlign.top:
            vMode = TextVMode.top;
            break;
          case TextVAlign.baseline:
            break;
        }
      }
    }
    // yerel: x taban çizgisi boyunca (genişlik faktörlü), y yukarı; birim = h
    final sx = e.mirrorX ? -1.0 : 1.0;
    final sy = e.mirrorY ? -1.0 : 1.0;
    final shear = math.tan(e.oblique);
    final local = Mat2D.translation(origin.x, origin.y)
        .multiply(Mat2D.rotation(rot))
        .multiply(Mat2D(h * wf * sx, 0, h * shear * sx, h * sy, 0, 0));
    final basis = m.multiply(local);
    final wh = h * m.scaleFactor;
    _addText(e.text, basis, hAnchor, vMode, 0, fitWidth, 1, color, key, wh);
  }

  void _emitMText(MTextEntity e, Mat2D m, int color, int key) {
    final text = mtextToPlain(e.text).trimRight();
    if (text.trim().isEmpty || e.height <= 0) return;
    final h = e.height;
    final att = e.attachment;
    final col = (att - 1) % 3;
    final row = (att - 1) ~/ 3;
    final hAnchor = col * 0.5;
    final vMode = row == 0
        ? TextVMode.blockTop
        : row == 1
            ? TextVMode.blockMiddle
            : TextVMode.blockBottom;
    var wf = 1.0;
    final st = doc.textStyle(e.style);
    if (st != null && st.widthFactor > 0) wf = st.widthFactor;
    final local = Mat2D.translation(e.insert.x, e.insert.y)
        .multiply(Mat2D.rotation(e.rotation))
        .multiply(Mat2D(h * wf, 0, 0, h, 0, 0));
    final basis = m.multiply(local);
    final wrap = e.width > 0 ? e.width / (h * wf) : 0.0;
    _addText(text, basis, hAnchor, vMode, wrap, 0, e.lineSpacing, color, key,
        h * m.scaleFactor);
  }

  void _addText(String text, Mat2D basis, double hAnchor, TextVMode vMode,
      double wrap, double fit, double spacing, int color, int key, double worldH) {
    // Yaklaşık sınır kutusu (görünürlük ayıklaması için)
    final lines = text.split('\n');
    var maxLen = 0;
    for (final l in lines) {
      if (l.length > maxLen) maxLen = l.length;
    }
    var w = fit > 0 ? fit : maxLen * 0.9;
    if (wrap > 0 && w > wrap) w = wrap;
    final hh = lines.length * 1.7 * spacing + 1;
    double x0 = -hAnchor * w, x1 = x0 + w;
    double y0, y1;
    switch (vMode) {
      case TextVMode.blockTop:
        y0 = -hh;
        y1 = 1;
        break;
      case TextVMode.blockMiddle:
        y0 = -hh / 2 - 1;
        y1 = hh / 2 + 1;
        break;
      case TextVMode.blockBottom:
        y0 = -1;
        y1 = hh;
        break;
      default:
        y0 = -1;
        y1 = 2;
    }
    if (wrap > 0) {
      // sarılan metin daha uzun olabilir
      y0 -= hh * 2;
      y1 += hh * 2;
    }
    final bb = BBox();
    for (final p in [Vec2(x0, y0), Vec2(x1, y0), Vec2(x1, y1), Vec2(x0, y1)]) {
      final q = basis.apply(p);
      bb.add(q.x, q.y);
    }
    _ext.addBox(bb);
    _texts.add(TextItem(
      text: text,
      basis: basis,
      hAnchor: hAnchor,
      vMode: vMode,
      wrapWidth: wrap,
      fitWidth: fit,
      lineSpacing: spacing <= 0 ? 1 : spacing,
      color: color,
      key: key,
      bbox: bb,
      worldHeight: worldH,
    ));
  }

  // ------------------------------------------------------------ TARAMA
  void _emitHatch(HatchEntity e, _Ctx ctx, Mat2D m, int color, int key) {
    if (e.loops.isEmpty) return;
    final rings = [for (final l in e.loops) l.points];
    if (e.solid || e.gradient) {
      final c = e.gradient ? (e.gradientColor1 ?? color) : color;
      _emitFill(rings, m, c, key);
      return;
    }
    if (e.patternLines.isEmpty) {
      _emitFill(rings, m, color, key, 0.25);
      return;
    }
    // Desen çizgileri OCS'de üretilir
    final bb = BBox();
    for (final r in rings) {
      for (final p in r) {
        bb.add(p.x, p.y);
      }
    }
    if (bb.isEmpty) return;
    final corners = [
      Vec2(bb.minX, bb.minY),
      Vec2(bb.maxX, bb.minY),
      Vec2(bb.maxX, bb.maxY),
      Vec2(bb.minX, bb.maxY)
    ];
    // Kenar listesi
    final edges = <double>[];
    for (final r in rings) {
      for (var i = 0; i < r.length; i++) {
        final a = r[i], b = r[(i + 1) % r.length];
        edges.addAll([a.x, a.y, b.x, b.y]);
      }
    }
    // Toplam çizgi sayısı tahmini
    var estimate = 0.0;
    for (final pl in e.patternLines) {
      final d = Vec2.polar(pl.angle, 1);
      final nrm = d.perp;
      final step = pl.offset.dot(nrm).abs();
      if (step <= 1e-12) continue;
      estimate += (bb.diagonal / step);
    }
    if (estimate > 20000) {
      // Çok yoğun desen: yarı saydam dolgu olarak göster
      _emitFill(rings, m, color, key, 0.3);
      return;
    }
    final segs = <Vec2>[];
    for (final pl in e.patternLines) {
      final d = Vec2.polar(pl.angle, 1);
      final nrm = d.perp;
      final step = pl.offset.dot(nrm);
      if (step.abs() <= 1e-12) continue;
      var kMin = double.infinity, kMax = -double.infinity;
      for (final c in corners) {
        final k = (c - pl.base).dot(nrm) / step;
        kMin = math.min(kMin, k);
        kMax = math.max(kMax, k);
      }
      for (var k = kMin.floor(); k <= kMax.ceil(); k++) {
        final q = pl.base + pl.offset * k.toDouble();
        // Doğru: q + t*d. Kenarlarla kesişimler
        final ts = <double>[];
        for (var i = 0; i < edges.length; i += 4) {
          final ax = edges[i], ay = edges[i + 1], bx = edges[i + 2], by = edges[i + 3];
          final ex = bx - ax, ey = by - ay;
          final denom = d.x * ey - d.y * ex;
          if (denom.abs() < 1e-14) continue;
          final wx = ax - q.x, wy = ay - q.y;
          final t = (wx * ey - wy * ex) / denom;
          final u = (wx * d.y - wy * d.x) / denom;
          // yarı-açık aralık: köşelerde çift sayımı önle
          if (u >= 0 && u < 1) ts.add(t);
        }
        if (ts.length < 2) continue;
        ts.sort();
        for (var i = 0; i + 1 < ts.length; i += 2) {
          final t0 = ts[i], t1 = ts[i + 1];
          if (pl.dashes.isEmpty) {
            segs..add(q + d * t0)..add(q + d * t1);
          } else {
            _dashSpan(q, d, t0, t1, pl.dashes, 0, segs);
          }
        }
        if (segs.length > 400000) break;
      }
    }
    final buf = _lineBufs[_bufKey(key, color)] ??= _DBuf();
    for (var i = 0; i + 1 < segs.length; i += 2) {
      final a = segs[i], b = segs[i + 1];
      final x0 = m.tx(a.x, a.y), y0 = m.ty(a.x, a.y);
      final x1 = m.tx(b.x, b.y), y1 = m.ty(b.x, b.y);
      buf.add4(x0, y0, x1, y1);
      _ext.add(x0, y0);
      _ext.add(x1, y1);
    }
    _segmentTotal += segs.length ~/ 2;
  }

  void _dashSpan(Vec2 q, Vec2 d, double t0, double t1, List<double> dashes,
      double phase, List<Vec2> out) {
    var total = 0.0;
    for (final x in dashes) {
      total += x.abs();
    }
    if (total <= 0) {
      out..add(q + d * t0)..add(q + d * t1);
      return;
    }
    if ((t1 - t0) / total > 500) {
      out..add(q + d * t0)..add(q + d * t1);
      return;
    }
    // Desen başlangıcı q'dan geçer (phase kadar kaymış)
    var start = t0 - ((t0 - phase) % total);
    if (start > t0) start -= total;
    var t = start;
    var i = 0;
    final dot = total * 0.01;
    while (t < t1) {
      final len = dashes[i].abs();
      final a = math.max(t, t0);
      final b = math.min(t + (dashes[i] == 0 ? dot : len), t1);
      if (dashes[i] >= 0 && b > a) {
        out..add(q + d * a)..add(q + d * b);
      }
      t += len;
      i = (i + 1) % dashes.length;
      if (len == 0 && dashes.every((x) => x == 0)) break;
    }
  }

  // ------------------------------------------------------------ bitiş
  Scene _finish() {
    final ext = _ext.isEmpty ? BBox.of(0, 0, 100, 100) : _ext.copy();
    // XLINE/RAY: kapsamın 10 katı kutuya kırp
    final big = math.max(ext.diagonal, 1.0) * 10;
    final c = ext.center;
    for (final x in _xlines) {
      final buf = _lineBufs[_bufKey(x.key, x.color)] ??= _DBuf();
      final dist = (x.base - c).length + big;
      final p0 = x.ray ? x.base : x.base - x.dir * dist;
      final p1 = x.base + x.dir * dist;
      buf.add4(p0.x, p0.y, p1.x, p1.y);
    }

    // Döşeme ızgarası
    const grid = 24;
    final tw = math.max(ext.width, 1e-9) / grid;
    final th = math.max(ext.height, 1e-9) / grid;
    int tileOf(double x, double y) {
      final tx = ((x - ext.minX) / tw).floor().clamp(0, grid - 1);
      final ty = ((y - ext.minY) / th).floor().clamp(0, grid - 1);
      return ty * grid + tx;
    }

    final lines = <LineBatch>[];
    _lineBufs.forEach((k, buf) {
      final key = k >> 32;
      final color = k & 0xFFFFFFFF;
      final tiles = <int, List<int>>{}; // tile -> segment indeksleri
      final segCount = buf.length ~/ 4;
      final d = buf.data;
      for (var s = 0; s < segCount; s++) {
        final t = tileOf(d[s * 4], d[s * 4 + 1]);
        (tiles[t] ??= []).add(s);
      }
      tiles.forEach((t, idxs) {
        final bb = BBox();
        for (final s in idxs) {
          bb.add(d[s * 4], d[s * 4 + 1]);
          bb.add(d[s * 4 + 2], d[s * 4 + 3]);
        }
        if (bb.isEmpty) return;
        final ox = bb.center.x, oy = bb.center.y;
        final f = Float32List(idxs.length * 4);
        var j = 0;
        for (final s in idxs) {
          f[j++] = d[s * 4] - ox;
          f[j++] = d[s * 4 + 1] - oy;
          f[j++] = d[s * 4 + 2] - ox;
          f[j++] = d[s * 4 + 3] - oy;
        }
        lines.add(LineBatch(color, key, ox, oy, f, bb));
      });
    });

    final points = <PointBatch>[];
    _pointBufs.forEach((k, buf) {
      final key = k >> 32;
      final color = k & 0xFFFFFFFF;
      final bb = BBox();
      final n = buf.length ~/ 2;
      for (var i = 0; i < n; i++) {
        bb.add(buf.data[i * 2], buf.data[i * 2 + 1]);
      }
      if (bb.isEmpty) return;
      final ox = bb.center.x, oy = bb.center.y;
      final f = Float32List(n * 2);
      for (var i = 0; i < n; i++) {
        f[i * 2] = buf.data[i * 2] - ox;
        f[i * 2 + 1] = buf.data[i * 2 + 1] - oy;
      }
      points.add(PointBatch(color, key, ox, oy, f, bb));
    });

    final fills = <FillItem>[];
    for (final fr in _fills) {
      final bb = BBox();
      for (final r in fr.rings) {
        for (var i = 0; i + 1 < r.length; i += 2) {
          bb.add(r[i], r[i + 1]);
        }
      }
      if (bb.isEmpty) continue;
      final ox = bb.center.x, oy = bb.center.y;
      final rings = <Float32List>[];
      for (final r in fr.rings) {
        final f = Float32List(r.length);
        for (var i = 0; i + 1 < r.length; i += 2) {
          f[i] = r[i] - ox;
          f[i + 1] = r[i + 1] - oy;
        }
        rings.add(f);
      }
      fills.add(FillItem(fr.color, fr.key, ox, oy, rings, bb, fr.alpha));
    }

    return Scene(
      lines: lines,
      points: points,
      fills: fills,
      texts: _texts,
      layers: _layers,
      keys: _keys,
      extents: ext,
      segmentTotal: _segmentTotal,
    );
  }
}
