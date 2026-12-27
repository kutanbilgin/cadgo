import 'dart:math' as math;

/// 2B nokta / vektör (değiştirilemez).
class Vec2 {
  final double x;
  final double y;
  const Vec2(this.x, this.y);

  static const zero = Vec2(0, 0);

  Vec2 operator +(Vec2 o) => Vec2(x + o.x, y + o.y);
  Vec2 operator -(Vec2 o) => Vec2(x - o.x, y - o.y);
  Vec2 operator *(double s) => Vec2(x * s, y * s);
  Vec2 operator -() => Vec2(-x, -y);

  double dot(Vec2 o) => x * o.x + y * o.y;
  double cross(Vec2 o) => x * o.y - y * o.x;
  double get length => math.sqrt(x * x + y * y);
  double get angle => math.atan2(y, x);
  Vec2 get perp => Vec2(-y, x);

  Vec2 normalized() {
    final l = length;
    return l == 0 ? this : Vec2(x / l, y / l);
  }

  double distanceTo(Vec2 o) {
    final dx = x - o.x, dy = y - o.y;
    return math.sqrt(dx * dx + dy * dy);
  }

  static Vec2 polar(double angle, double r) =>
      Vec2(math.cos(angle) * r, math.sin(angle) * r);

  @override
  String toString() => 'Vec2($x, $y)';
}

/// 3B vektör (OCS / ekstrüzyon hesapları için).
class Vec3 {
  final double x, y, z;
  const Vec3(this.x, this.y, this.z);
  static const zAxis = Vec3(0, 0, 1);

  Vec3 cross(Vec3 o) =>
      Vec3(y * o.z - z * o.y, z * o.x - x * o.z, x * o.y - y * o.x);
  double get length => math.sqrt(x * x + y * y + z * z);
  Vec3 normalized() {
    final l = length;
    return l == 0 ? this : Vec3(x / l, y / l, z / l);
  }

  bool get isDefaultExtrusion =>
      x.abs() < 1e-9 && y.abs() < 1e-9 && z > 0;
}

/// Eksen hizalı sınır kutusu (değiştirilebilir).
class BBox {
  double minX = double.infinity;
  double minY = double.infinity;
  double maxX = -double.infinity;
  double maxY = -double.infinity;

  BBox();
  BBox.of(this.minX, this.minY, this.maxX, this.maxY);

  bool get isEmpty => minX > maxX || minY > maxY;
  double get width => maxX - minX;
  double get height => maxY - minY;
  Vec2 get center => Vec2((minX + maxX) / 2, (minY + maxY) / 2);
  double get diagonal => math.sqrt(width * width + height * height);

  void add(double x, double y) {
    if (!x.isFinite || !y.isFinite) return;
    if (x < minX) minX = x;
    if (x > maxX) maxX = x;
    if (y < minY) minY = y;
    if (y > maxY) maxY = y;
  }

  void addBox(BBox b) {
    if (b.isEmpty) return;
    add(b.minX, b.minY);
    add(b.maxX, b.maxY);
  }

  bool intersects(double x0, double y0, double x1, double y1) =>
      !(maxX < x0 || minX > x1 || maxY < y0 || minY > y1);

  BBox copy() => BBox.of(minX, minY, maxX, maxY);

  @override
  String toString() => 'BBox($minX, $minY, $maxX, $maxY)';
}

/// 2B afin dönüşüm:  x' = a*x + c*y + e ;  y' = b*x + d*y + f
class Mat2D {
  final double a, b, c, d, e, f;
  const Mat2D(this.a, this.b, this.c, this.d, this.e, this.f);

  static const identity = Mat2D(1, 0, 0, 1, 0, 0);

  factory Mat2D.translation(double tx, double ty) => Mat2D(1, 0, 0, 1, tx, ty);
  factory Mat2D.scaling(double sx, double sy) => Mat2D(sx, 0, 0, sy, 0, 0);
  factory Mat2D.rotation(double r) {
    final cs = math.cos(r), sn = math.sin(r);
    return Mat2D(cs, sn, -sn, cs, 0, 0);
  }

  /// Rastgele eksen algoritması (Arbitrary Axis Algorithm) ile OCS -> WCS,
  /// XY düzlemine izdüşüm. [elevation] OCS z değeri.
  factory Mat2D.ocs(Vec3 n, [double elevation = 0]) {
    if (n.isDefaultExtrusion) {
      return elevation == 0 ? identity : identity;
    }
    final nn = n.normalized();
    const limit = 1.0 / 64.0;
    Vec3 ax;
    if (nn.x.abs() < limit && nn.y.abs() < limit) {
      ax = const Vec3(0, 1, 0).cross(nn).normalized();
    } else {
      ax = Vec3.zAxis.cross(nn).normalized();
    }
    final ay = nn.cross(ax).normalized();
    return Mat2D(ax.x, ax.y, ay.x, ay.y, nn.x * elevation, nn.y * elevation);
  }

  /// this * o  (önce o, sonra this uygulanır)
  Mat2D multiply(Mat2D o) => Mat2D(
        a * o.a + c * o.b,
        b * o.a + d * o.b,
        a * o.c + c * o.d,
        b * o.c + d * o.d,
        a * o.e + c * o.f + e,
        b * o.e + d * o.f + f,
      );

  Vec2 apply(Vec2 p) => Vec2(a * p.x + c * p.y + e, b * p.x + d * p.y + f);
  double tx(double x, double y) => a * x + c * y + e;
  double ty(double x, double y) => b * x + d * y + f;

  /// Doğrusal kısım (öteleme yok)
  Vec2 applyVector(Vec2 v) => Vec2(a * v.x + c * v.y, b * v.x + d * v.y);

  double get determinant => a * d - b * c;

  /// Ortalama ölçek (tolerans hesapları için)
  double get scaleFactor => math.sqrt(determinant.abs());

  bool get isIdentity =>
      a == 1 && b == 0 && c == 0 && d == 1 && e == 0 && f == 0;

  Mat2D inverse() {
    final det = determinant;
    if (det == 0) return identity;
    final ia = d / det, ib = -b / det, ic = -c / det, id = a / det;
    return Mat2D(ia, ib, ic, id, -(ia * e + ic * f), -(ib * e + id * f));
  }
}

const double twoPi = math.pi * 2;

/// Açıyı [0, 2π) aralığına getirir.
double normalizeAngle(double a) {
  a %= twoPi;
  if (a < 0) a += twoPi;
  return a;
}

double degToRad(double d) => d * math.pi / 180.0;
double radToDeg(double r) => r * 180.0 / math.pi;
