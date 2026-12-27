import 'dart:math' as math;

import 'geometry.dart';

/// Eğrileri çizgi parçalarına dönüştüren yardımcılar.
///
/// [tol] dünya biriminde izin verilen en büyük kiriş sapmasıdır.

int arcSegmentCount(double radius, double sweep, double tol) {
  sweep = sweep.abs();
  if (radius <= 0 || sweep == 0) return 1;
  double step;
  if (tol <= 0 || tol >= radius) {
    step = math.pi / 4;
  } else {
    step = 2 * math.acos(1 - tol / radius);
  }
  // Tam daire için en az 32, en çok 1024 parça.
  final minStep = twoPi / 1024;
  final maxStep = twoPi / 32;
  step = step.clamp(minStep, maxStep);
  return math.max(1, (sweep / step).ceil());
}

/// Merkez, yarıçap ve açılardan (radyan, CCW) yay noktaları.
List<Vec2> arcPoints(Vec2 c, double r, double start, double end, double tol,
    {bool ccw = true}) {
  double sweep;
  if (ccw) {
    sweep = normalizeAngle(end - start);
    if (sweep < 1e-12) sweep = twoPi;
  } else {
    sweep = -normalizeAngle(start - end);
    if (sweep > -1e-12) sweep = -twoPi;
  }
  final n = arcSegmentCount(r, sweep, tol);
  final pts = <Vec2>[];
  for (var i = 0; i <= n; i++) {
    final a = start + sweep * i / n;
    pts.add(Vec2(c.x + r * math.cos(a), c.y + r * math.sin(a)));
  }
  return pts;
}

List<Vec2> circlePoints(Vec2 c, double r, double tol) {
  final n = arcSegmentCount(r, twoPi, tol);
  final pts = <Vec2>[];
  for (var i = 0; i <= n; i++) {
    final a = twoPi * i / n;
    pts.add(Vec2(c.x + r * math.cos(a), c.y + r * math.sin(a)));
  }
  return pts;
}

/// Elips: merkez, büyük eksen vektörü, oran, parametre aralığı (radyan).
List<Vec2> ellipsePoints(Vec2 c, Vec2 major, double ratio, double startParam,
    double endParam, double tol,
    {bool ccw = true}) {
  final a = major.length;
  final b = a * ratio;
  final rot = major.angle;
  double sweep;
  if (ccw) {
    sweep = normalizeAngle(endParam - startParam);
    if (sweep < 1e-12) sweep = twoPi;
  } else {
    sweep = -normalizeAngle(startParam - endParam);
    if (sweep > -1e-12) sweep = -twoPi;
  }
  final n = arcSegmentCount(math.max(a, b), sweep, tol);
  final cs = math.cos(rot), sn = math.sin(rot);
  final pts = <Vec2>[];
  for (var i = 0; i <= n; i++) {
    final t = startParam + sweep * i / n;
    final x = a * math.cos(t), y = b * math.sin(t);
    pts.add(Vec2(c.x + x * cs - y * sn, c.y + x * sn + y * cs));
  }
  return pts;
}

/// İki nokta arasındaki bulge (tümsek) yayı. Başlangıç noktası hariç,
/// bitiş noktası dahil noktaları [out] listesine ekler.
void bulgeArc(Vec2 p1, Vec2 p2, double bulge, double tol, List<Vec2> out) {
  if (bulge.abs() < 1e-10) {
    out.add(p2);
    return;
  }
  final chord = p1.distanceTo(p2);
  if (chord < 1e-12) {
    out.add(p2);
    return;
  }
  final theta = 4 * math.atan(bulge); // kapsanan açı (işaretli)
  final r = chord / (2 * math.sin(theta.abs() / 2));
  final mid = (p1 + p2) * 0.5;
  final dir = (p2 - p1).normalized();
  // Merkez kirişin dik açıortayı üzerinde
  final h = r * math.cos(theta.abs() / 2);
  final sign = bulge > 0 ? 1.0 : -1.0;
  final center = mid + dir.perp * (h * sign);
  final a1 = (p1 - center).angle;
  final n = arcSegmentCount(r, theta, tol);
  for (var i = 1; i <= n; i++) {
    final a = a1 + theta * i / n;
    out.add(i == n ? p2 : Vec2(center.x + r * math.cos(a), center.y + r * math.sin(a)));
  }
}

/// NURBS eğrisini de Boor algoritmasıyla örnekler.
List<Vec2> nurbsPoints(int degree, List<double> knots, List<Vec2> ctrl,
    List<double> weights, double tol, double extentHint) {
  final n = ctrl.length;
  if (n < 2) return List.of(ctrl);
  var p = degree;
  if (p < 1) p = 1;
  if (p >= n) p = n - 1;
  var k = knots;
  if (k.length != n + p + 1) {
    // Düğüm vektörü bozuk: tekdüze sıkıştırılmış (clamped) vektör üret.
    k = [];
    for (var i = 0; i <= p; i++) {
      k.add(0);
    }
    final inner = n - p - 1;
    for (var i = 1; i <= inner; i++) {
      k.add(i / (inner + 1));
    }
    for (var i = 0; i <= p; i++) {
      k.add(1);
    }
  }
  final w = weights.length == n ? weights : List<double>.filled(n, 1.0);
  final t0 = k[p], t1 = k[n];
  if (!(t1 > t0)) return List.of(ctrl);

  // Kontrol çokgeni uzunluğuna göre örnek sayısı
  double polyLen = 0;
  for (var i = 1; i < n; i++) {
    polyLen += ctrl[i].distanceTo(ctrl[i - 1]);
  }
  var samples = (n - p) * 12;
  if (tol > 0) {
    samples = math.max(samples, (polyLen / (tol * 40)).ceil());
  }
  samples = samples.clamp(8, 2000);

  final out = <Vec2>[];
  final dx = List<double>.filled(p + 1, 0);
  final dy = List<double>.filled(p + 1, 0);
  final dw = List<double>.filled(p + 1, 0);
  for (var s = 0; s <= samples; s++) {
    var t = t0 + (t1 - t0) * s / samples;
    if (s == samples) t = t1;
    // Aralık bul
    var span = p;
    while (span < n - 1 && t >= k[span + 1]) {
      span++;
    }
    for (var j = 0; j <= p; j++) {
      final idx = span - p + j;
      final wi = w[idx];
      dx[j] = ctrl[idx].x * wi;
      dy[j] = ctrl[idx].y * wi;
      dw[j] = wi;
    }
    for (var r = 1; r <= p; r++) {
      for (var j = p; j >= r; j--) {
        final i = span - p + j;
        final denom = k[i + p - r + 1] - k[i];
        final alpha = denom == 0 ? 0.0 : (t - k[i]) / denom;
        dx[j] = (1 - alpha) * dx[j - 1] + alpha * dx[j];
        dy[j] = (1 - alpha) * dy[j - 1] + alpha * dy[j];
        dw[j] = (1 - alpha) * dw[j - 1] + alpha * dw[j];
      }
    }
    final ww = dw[p] == 0 ? 1.0 : dw[p];
    out.add(Vec2(dx[p] / ww, dy[p] / ww));
  }
  return out;
}

/// Uydurma noktalarından geçen eğri (Catmull-Rom yaklaşımı).
List<Vec2> fitPointsCurve(List<Vec2> fit, bool closed) {
  if (fit.length < 3) return List.of(fit);
  final pts = <Vec2>[];
  final n = fit.length;
  Vec2 at(int i) {
    if (closed) return fit[(i % n + n) % n];
    if (i < 0) return fit[0] * 2 - fit[1];
    if (i >= n) return fit[n - 1] * 2 - fit[n - 2];
    return fit[i];
  }

  final segs = closed ? n : n - 1;
  const steps = 12;
  for (var i = 0; i < segs; i++) {
    final p0 = at(i - 1), p1 = at(i), p2 = at(i + 1), p3 = at(i + 2);
    for (var s = 0; s < steps; s++) {
      final t = s / steps;
      final t2 = t * t, t3 = t2 * t;
      final x = 0.5 *
          ((2 * p1.x) +
              (-p0.x + p2.x) * t +
              (2 * p0.x - 5 * p1.x + 4 * p2.x - p3.x) * t2 +
              (-p0.x + 3 * p1.x - 3 * p2.x + p3.x) * t3);
      final y = 0.5 *
          ((2 * p1.y) +
              (-p0.y + p2.y) * t +
              (2 * p0.y - 5 * p1.y + 4 * p2.y - p3.y) * t2 +
              (-p0.y + 3 * p1.y - 3 * p2.y + p3.y) * t3);
      pts.add(Vec2(x, y));
    }
  }
  pts.add(closed ? fit[0] : fit[n - 1]);
  return pts;
}

/// Kapalı çokgenin işaretli alanı (CCW pozitif).
double polygonArea(List<Vec2> pts) {
  double a = 0;
  for (var i = 0, j = pts.length - 1; i < pts.length; j = i++) {
    a += (pts[j].x * pts[i].y) - (pts[i].x * pts[j].y);
  }
  return a / 2;
}
