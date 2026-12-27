//! Temel geometri: vektörler, afin dönüşümler, sınır kutuları, OCS.

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

pub const TWO_PI: f64 = PI * 2.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct V2 {
    pub x: f64,
    pub y: f64,
}

impl V2 {
    pub const ZERO: V2 = V2 { x: 0.0, y: 0.0 };
    #[inline]
    pub const fn new(x: f64, y: f64) -> V2 {
        V2 { x, y }
    }
    #[inline]
    pub fn add(self, o: V2) -> V2 {
        V2::new(self.x + o.x, self.y + o.y)
    }
    #[inline]
    pub fn sub(self, o: V2) -> V2 {
        V2::new(self.x - o.x, self.y - o.y)
    }
    #[inline]
    pub fn mul(self, s: f64) -> V2 {
        V2::new(self.x * s, self.y * s)
    }
    #[inline]
    pub fn dot(self, o: V2) -> f64 {
        self.x * o.x + self.y * o.y
    }
    #[inline]
    pub fn cross(self, o: V2) -> f64 {
        self.x * o.y - self.y * o.x
    }
    #[inline]
    pub fn len(self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    #[inline]
    pub fn angle(self) -> f64 {
        self.y.atan2(self.x)
    }
    #[inline]
    pub fn perp(self) -> V2 {
        V2::new(-self.y, self.x)
    }
    pub fn norm(self) -> V2 {
        let l = self.len();
        if l == 0.0 {
            self
        } else {
            V2::new(self.x / l, self.y / l)
        }
    }
    #[inline]
    pub fn dist(self, o: V2) -> f64 {
        self.sub(o).len()
    }
    #[inline]
    pub fn polar(a: f64, r: f64) -> V2 {
        V2::new(a.cos() * r, a.sin() * r)
    }
    #[inline]
    pub fn lerp(self, o: V2, t: f64) -> V2 {
        V2::new(self.x + (o.x - self.x) * t, self.y + (o.y - self.y) * t)
    }
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl V3 {
    pub const ZERO: V3 = V3 { x: 0.0, y: 0.0, z: 0.0 };
    pub const Z: V3 = V3 { x: 0.0, y: 0.0, z: 1.0 };
    #[inline]
    pub const fn new(x: f64, y: f64, z: f64) -> V3 {
        V3 { x, y, z }
    }
    #[inline]
    pub fn xy(self) -> V2 {
        V2::new(self.x, self.y)
    }
    #[inline]
    pub fn from2(p: V2, z: f64) -> V3 {
        V3::new(p.x, p.y, z)
    }
    pub fn cross(self, o: V3) -> V3 {
        V3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn dot(self, o: V3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> V3 {
        let l = self.len();
        if l == 0.0 {
            self
        } else {
            V3::new(self.x / l, self.y / l, self.z / l)
        }
    }
    pub fn add(self, o: V3) -> V3 {
        V3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(self, o: V3) -> V3 {
        V3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn mul(self, s: f64) -> V3 {
        V3::new(self.x * s, self.y * s, self.z * s)
    }
    /// Varsayılan ekstrüzyon (0,0,1) mi?
    pub fn is_default_extrusion(self) -> bool {
        self.x.abs() < 1e-9 && self.y.abs() < 1e-9 && self.z > 0.0
    }
}

/// Eksen hizalı sınır kutusu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BBox {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl Default for BBox {
    fn default() -> Self {
        BBox::EMPTY
    }
}

impl BBox {
    pub const EMPTY: BBox = BBox {
        min_x: f64::INFINITY,
        min_y: f64::INFINITY,
        max_x: f64::NEG_INFINITY,
        max_y: f64::NEG_INFINITY,
    };
    pub fn new(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> BBox {
        BBox { min_x, min_y, max_x, max_y }
    }
    pub fn is_empty(&self) -> bool {
        self.min_x > self.max_x || self.min_y > self.max_y
    }
    pub fn add(&mut self, x: f64, y: f64) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        if x < self.min_x {
            self.min_x = x;
        }
        if x > self.max_x {
            self.max_x = x;
        }
        if y < self.min_y {
            self.min_y = y;
        }
        if y > self.max_y {
            self.max_y = y;
        }
    }
    pub fn add_pt(&mut self, p: V2) {
        self.add(p.x, p.y)
    }
    pub fn add_box(&mut self, b: &BBox) {
        if !b.is_empty() {
            self.add(b.min_x, b.min_y);
            self.add(b.max_x, b.max_y);
        }
    }
    pub fn width(&self) -> f64 {
        self.max_x - self.min_x
    }
    pub fn height(&self) -> f64 {
        self.max_y - self.min_y
    }
    pub fn center(&self) -> V2 {
        V2::new((self.min_x + self.max_x) / 2.0, (self.min_y + self.max_y) / 2.0)
    }
    pub fn diagonal(&self) -> f64 {
        (self.width().powi(2) + self.height().powi(2)).sqrt()
    }
    pub fn intersects(&self, o: &BBox) -> bool {
        !(self.max_x < o.min_x || self.min_x > o.max_x || self.max_y < o.min_y || self.min_y > o.max_y)
    }
    pub fn contains_box(&self, o: &BBox) -> bool {
        o.min_x >= self.min_x && o.max_x <= self.max_x && o.min_y >= self.min_y && o.max_y <= self.max_y
    }
    pub fn expanded(&self, d: f64) -> BBox {
        BBox::new(self.min_x - d, self.min_y - d, self.max_x + d, self.max_y + d)
    }
}

/// 2B afin dönüşüm: x' = a*x + c*y + e ; y' = b*x + d*y + f
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct M2 {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
}

impl Default for M2 {
    fn default() -> Self {
        M2::IDENTITY
    }
}

impl M2 {
    pub const IDENTITY: M2 = M2 { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };
    pub fn translate(tx: f64, ty: f64) -> M2 {
        M2 { e: tx, f: ty, ..M2::IDENTITY }
    }
    pub fn scale(sx: f64, sy: f64) -> M2 {
        M2 { a: sx, d: sy, ..M2::IDENTITY }
    }
    pub fn rotate(r: f64) -> M2 {
        let (s, c) = r.sin_cos();
        M2 { a: c, b: s, c: -s, d: c, e: 0.0, f: 0.0 }
    }
    /// Noktalar etrafında döndürme
    pub fn rotate_about(p: V2, r: f64) -> M2 {
        M2::translate(p.x, p.y).mul(&M2::rotate(r)).mul(&M2::translate(-p.x, -p.y))
    }
    pub fn scale_about(p: V2, s: f64) -> M2 {
        M2::translate(p.x, p.y).mul(&M2::scale(s, s)).mul(&M2::translate(-p.x, -p.y))
    }
    /// p1-p2 doğrusuna göre aynalama
    pub fn mirror(p1: V2, p2: V2) -> M2 {
        let d = p2.sub(p1).norm();
        if d.len() == 0.0 {
            return M2::IDENTITY;
        }
        let (dx, dy) = (d.x, d.y);
        let a = dx * dx - dy * dy;
        let b = 2.0 * dx * dy;
        let refl = M2 { a, b, c: b, d: -a, e: 0.0, f: 0.0 };
        M2::translate(p1.x, p1.y).mul(&refl).mul(&M2::translate(-p1.x, -p1.y))
    }
    /// Rastgele eksen algoritması ile OCS -> WCS (XY izdüşümü)
    pub fn ocs(n: V3) -> M2 {
        if n.is_default_extrusion() {
            return M2::IDENTITY;
        }
        let (ax, ay, _) = ocs_axes(n);
        M2 { a: ax.x, b: ax.y, c: ay.x, d: ay.y, e: 0.0, f: 0.0 }
    }
    /// self * o (önce o uygulanır)
    pub fn mul(&self, o: &M2) -> M2 {
        M2 {
            a: self.a * o.a + self.c * o.b,
            b: self.b * o.a + self.d * o.b,
            c: self.a * o.c + self.c * o.d,
            d: self.b * o.c + self.d * o.d,
            e: self.a * o.e + self.c * o.f + self.e,
            f: self.b * o.e + self.d * o.f + self.f,
        }
    }
    #[inline]
    pub fn apply(&self, p: V2) -> V2 {
        V2::new(self.a * p.x + self.c * p.y + self.e, self.b * p.x + self.d * p.y + self.f)
    }
    #[inline]
    pub fn apply_vec(&self, v: V2) -> V2 {
        V2::new(self.a * v.x + self.c * v.y, self.b * v.x + self.d * v.y)
    }
    pub fn det(&self) -> f64 {
        self.a * self.d - self.b * self.c
    }
    pub fn scale_factor(&self) -> f64 {
        self.det().abs().sqrt()
    }
    pub fn inverse(&self) -> M2 {
        let det = self.det();
        if det == 0.0 {
            return M2::IDENTITY;
        }
        let ia = self.d / det;
        let ib = -self.b / det;
        let ic = -self.c / det;
        let id = self.a / det;
        M2 { a: ia, b: ib, c: ic, d: id, e: -(ia * self.e + ic * self.f), f: -(ib * self.e + id * self.f) }
    }
    /// Açıyı dönüştürür (yön vektörü üzerinden)
    pub fn apply_angle(&self, a: f64) -> f64 {
        self.apply_vec(V2::polar(a, 1.0)).angle()
    }
}

/// OCS eksenleri (Ax, Ay, N)
pub fn ocs_axes(n: V3) -> (V3, V3, V3) {
    let nn = n.norm();
    let limit = 1.0 / 64.0;
    let ax = if nn.x.abs() < limit && nn.y.abs() < limit {
        V3::new(0.0, 1.0, 0.0).cross(nn).norm()
    } else {
        V3::Z.cross(nn).norm()
    };
    let ay = nn.cross(ax).norm();
    (ax, ay, nn)
}

/// 3B afin dönüşüm (3x4): satır-öncelikli [m0 m1 m2 m3; m4 m5 m6 m7; m8 m9 m10 m11]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct M3(pub [f64; 12]);

impl M3 {
    pub const IDENTITY: M3 = M3([1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
    pub fn translate(t: V3) -> M3 {
        M3([1.0, 0.0, 0.0, t.x, 0.0, 1.0, 0.0, t.y, 0.0, 0.0, 1.0, t.z])
    }
    pub fn scale(s: V3) -> M3 {
        M3([s.x, 0.0, 0.0, 0.0, 0.0, s.y, 0.0, 0.0, 0.0, 0.0, s.z, 0.0])
    }
    pub fn rotate_z(r: f64) -> M3 {
        let (s, c) = r.sin_cos();
        M3([c, -s, 0.0, 0.0, s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0])
    }
    pub fn ocs(n: V3) -> M3 {
        if n.is_default_extrusion() {
            return M3::IDENTITY;
        }
        let (ax, ay, nz) = ocs_axes(n);
        M3([ax.x, ay.x, nz.x, 0.0, ax.y, ay.y, nz.y, 0.0, ax.z, ay.z, nz.z, 0.0])
    }
    pub fn mul(&self, o: &M3) -> M3 {
        let a = &self.0;
        let b = &o.0;
        let mut r = [0.0; 12];
        for i in 0..3 {
            for j in 0..4 {
                let mut v = a[i * 4] * b[j] + a[i * 4 + 1] * b[4 + j] + a[i * 4 + 2] * b[8 + j];
                if j == 3 {
                    v += a[i * 4 + 3];
                }
                r[i * 4 + j] = v;
            }
        }
        M3(r)
    }
    #[inline]
    pub fn apply(&self, p: V3) -> V3 {
        let m = &self.0;
        V3::new(
            m[0] * p.x + m[1] * p.y + m[2] * p.z + m[3],
            m[4] * p.x + m[5] * p.y + m[6] * p.z + m[7],
            m[8] * p.x + m[9] * p.y + m[10] * p.z + m[11],
        )
    }
    pub fn apply_vec(&self, p: V3) -> V3 {
        let m = &self.0;
        V3::new(
            m[0] * p.x + m[1] * p.y + m[2] * p.z,
            m[4] * p.x + m[5] * p.y + m[6] * p.z,
            m[8] * p.x + m[9] * p.y + m[10] * p.z,
        )
    }
    pub fn scale_factor(&self) -> f64 {
        let m = &self.0;
        (m[0] * m[5] - m[1] * m[4]).abs().sqrt().max(1e-12)
    }
}

pub fn normalize_angle(a: f64) -> f64 {
    let mut r = a % TWO_PI;
    if r < 0.0 {
        r += TWO_PI;
    }
    r
}

pub fn deg(r: f64) -> f64 {
    r * 180.0 / PI
}
pub fn rad(d: f64) -> f64 {
    d * PI / 180.0
}

/// Noktanın doğru parçasına uzaklığı
pub fn dist_point_segment(p: V2, a: V2, b: V2) -> f64 {
    let ab = b.sub(a);
    let l2 = ab.dot(ab);
    if l2 == 0.0 {
        return p.dist(a);
    }
    let t = (p.sub(a).dot(ab) / l2).clamp(0.0, 1.0);
    p.dist(a.add(ab.mul(t)))
}

/// Kapalı çokgenin işaretli alanı
pub fn polygon_area(pts: &[V2]) -> f64 {
    let n = pts.len();
    if n < 3 {
        return 0.0;
    }
    let mut a = 0.0;
    let mut j = n - 1;
    for i in 0..n {
        a += pts[j].x * pts[i].y - pts[i].x * pts[j].y;
        j = i;
    }
    a / 2.0
}

/// İki doğru parçasının kesişimi
pub fn segment_intersection(a: V2, b: V2, c: V2, d: V2) -> Option<V2> {
    let r = b.sub(a);
    let s = d.sub(c);
    let den = r.cross(s);
    if den.abs() < 1e-15 {
        return None;
    }
    let t = c.sub(a).cross(s) / den;
    let u = c.sub(a).cross(r) / den;
    if (-1e-12..=1.0 + 1e-12).contains(&t) && (-1e-12..=1.0 + 1e-12).contains(&u) {
        Some(a.add(r.mul(t)))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ocs_flip() {
        let m = M2::ocs(V3::new(0.0, 0.0, -1.0));
        let p = m.apply(V2::new(3.0, 4.0));
        assert!((p.x + 3.0).abs() < 1e-9 && (p.y - 4.0).abs() < 1e-9);
    }
    #[test]
    fn mirror_matrix() {
        let m = M2::mirror(V2::new(0.0, 0.0), V2::new(0.0, 1.0));
        let p = m.apply(V2::new(2.0, 5.0));
        assert!((p.x + 2.0).abs() < 1e-9 && (p.y - 5.0).abs() < 1e-9);
        assert!(m.det() < 0.0);
    }
    #[test]
    fn m3_compose() {
        let m = M3::translate(V3::new(1.0, 2.0, 3.0)).mul(&M3::rotate_z(std::f64::consts::FRAC_PI_2));
        let p = m.apply(V3::new(1.0, 0.0, 0.0));
        assert!((p.x - 1.0).abs() < 1e-9 && (p.y - 3.0).abs() < 1e-9 && (p.z - 3.0).abs() < 1e-9);
    }
}
