//! Eğrileri çizgi parçalarına dönüştürme.

use crate::geom::*;

pub fn arc_segment_count(radius: f64, sweep: f64, tol: f64) -> usize {
    let sweep = sweep.abs();
    if radius <= 0.0 || sweep == 0.0 {
        return 1;
    }
    let mut step = if tol <= 0.0 || tol >= radius {
        std::f64::consts::FRAC_PI_4
    } else {
        2.0 * (1.0 - tol / radius).acos()
    };
    step = step.clamp(TWO_PI / 1024.0, TWO_PI / 32.0);
    ((sweep / step).ceil() as usize).max(1)
}

fn sweep_of(start: f64, end: f64, ccw: bool) -> f64 {
    if ccw {
        let s = normalize_angle(end - start);
        if s < 1e-12 { TWO_PI } else { s }
    } else {
        let s = -normalize_angle(start - end);
        if s > -1e-12 { -TWO_PI } else { s }
    }
}

pub fn arc_points(c: V2, r: f64, start: f64, end: f64, tol: f64, ccw: bool) -> Vec<V2> {
    let sweep = sweep_of(start, end, ccw);
    let n = arc_segment_count(r, sweep, tol);
    (0..=n)
        .map(|i| {
            let a = start + sweep * i as f64 / n as f64;
            V2::new(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect()
}

pub fn circle_points(c: V2, r: f64, tol: f64) -> Vec<V2> {
    let n = arc_segment_count(r, TWO_PI, tol);
    (0..=n)
        .map(|i| {
            let a = TWO_PI * i as f64 / n as f64;
            V2::new(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect()
}

pub fn ellipse_points(c: V2, major: V2, ratio: f64, sp: f64, ep: f64, tol: f64, ccw: bool) -> Vec<V2> {
    let a = major.len();
    let b = a * ratio;
    let rot = major.angle();
    let sweep = sweep_of(sp, ep, ccw);
    let n = arc_segment_count(a.max(b), sweep, tol);
    let (sn, cs) = rot.sin_cos();
    (0..=n)
        .map(|i| {
            let t = sp + sweep * i as f64 / n as f64;
            let (x, y) = (a * t.cos(), b * t.sin());
            V2::new(c.x + x * cs - y * sn, c.y + x * sn + y * cs)
        })
        .collect()
}

/// Bulge yayı: başlangıç hariç, bitiş dahil noktaları ekler.
pub fn bulge_arc(p1: V2, p2: V2, bulge: f64, tol: f64, out: &mut Vec<V2>) {
    if bulge.abs() < 1e-10 {
        out.push(p2);
        return;
    }
    let chord = p1.dist(p2);
    if chord < 1e-12 {
        out.push(p2);
        return;
    }
    let theta = 4.0 * bulge.atan();
    let r = chord / (2.0 * (theta.abs() / 2.0).sin());
    let mid = p1.add(p2).mul(0.5);
    let dir = p2.sub(p1).norm();
    let h = r * (theta.abs() / 2.0).cos();
    let sign = if bulge > 0.0 { 1.0 } else { -1.0 };
    let center = mid.add(dir.perp().mul(h * sign));
    let a1 = p1.sub(center).angle();
    let n = arc_segment_count(r, theta, tol);
    for i in 1..=n {
        if i == n {
            out.push(p2);
        } else {
            let a = a1 + theta * i as f64 / n as f64;
            out.push(V2::new(center.x + r * a.cos(), center.y + r * a.sin()));
        }
    }
}

/// Bulge yayının merkezi ve yarıçapı
pub fn bulge_center(p1: V2, p2: V2, bulge: f64) -> Option<(V2, f64)> {
    if bulge.abs() < 1e-10 {
        return None;
    }
    let chord = p1.dist(p2);
    if chord < 1e-12 {
        return None;
    }
    let theta = 4.0 * bulge.atan();
    let r = chord / (2.0 * (theta.abs() / 2.0).sin());
    let mid = p1.add(p2).mul(0.5);
    let dir = p2.sub(p1).norm();
    let h = r * (theta.abs() / 2.0).cos();
    let sign = if bulge > 0.0 { 1.0 } else { -1.0 };
    Some((mid.add(dir.perp().mul(h * sign)), r))
}

/// NURBS (de Boor). Kontrol noktaları 2B.
pub fn nurbs_points(degree: usize, knots: &[f64], ctrl: &[V2], weights: &[f64], tol: f64) -> Vec<V2> {
    let n = ctrl.len();
    if n < 2 {
        return ctrl.to_vec();
    }
    let p = degree.max(1).min(n - 1);
    let mut k: Vec<f64> = knots.to_vec();
    if k.len() != n + p + 1 {
        k.clear();
        k.extend(std::iter::repeat(0.0).take(p + 1));
        let inner = n - p - 1;
        for i in 1..=inner {
            k.push(i as f64 / (inner + 1) as f64);
        }
        k.extend(std::iter::repeat(1.0).take(p + 1));
    }
    let w: Vec<f64> = if weights.len() == n { weights.to_vec() } else { vec![1.0; n] };
    let (t0, t1) = (k[p], k[n]);
    if !(t1 > t0) {
        return ctrl.to_vec();
    }
    let poly_len: f64 = ctrl.windows(2).map(|s| s[0].dist(s[1])).sum();
    let mut samples = (n - p) * 12;
    if tol > 0.0 {
        samples = samples.max((poly_len / (tol * 40.0)).ceil() as usize);
    }
    let samples = samples.clamp(8, 2000);
    let mut out = Vec::with_capacity(samples + 1);
    let mut dx = vec![0.0; p + 1];
    let mut dy = vec![0.0; p + 1];
    let mut dw = vec![0.0; p + 1];
    for s in 0..=samples {
        let t = if s == samples { t1 } else { t0 + (t1 - t0) * s as f64 / samples as f64 };
        let mut span = p;
        while span < n - 1 && t >= k[span + 1] {
            span += 1;
        }
        for j in 0..=p {
            let idx = span - p + j;
            dx[j] = ctrl[idx].x * w[idx];
            dy[j] = ctrl[idx].y * w[idx];
            dw[j] = w[idx];
        }
        for r in 1..=p {
            for j in (r..=p).rev() {
                let i = span - p + j;
                let denom = k[i + p - r + 1] - k[i];
                let alpha = if denom == 0.0 { 0.0 } else { (t - k[i]) / denom };
                dx[j] = (1.0 - alpha) * dx[j - 1] + alpha * dx[j];
                dy[j] = (1.0 - alpha) * dy[j - 1] + alpha * dy[j];
                dw[j] = (1.0 - alpha) * dw[j - 1] + alpha * dw[j];
            }
        }
        let ww = if dw[p] == 0.0 { 1.0 } else { dw[p] };
        out.push(V2::new(dx[p] / ww, dy[p] / ww));
    }
    out
}

/// Uydurma noktalarından geçen eğri (Catmull-Rom).
pub fn fit_points_curve(fit: &[V2], closed: bool) -> Vec<V2> {
    let n = fit.len();
    if n < 3 {
        return fit.to_vec();
    }
    let at = |i: isize| -> V2 {
        if closed {
            return fit[((i % n as isize + n as isize) % n as isize) as usize];
        }
        if i < 0 {
            return fit[0].mul(2.0).sub(fit[1]);
        }
        if i as usize >= n {
            return fit[n - 1].mul(2.0).sub(fit[n - 2]);
        }
        fit[i as usize]
    };
    let segs = if closed { n } else { n - 1 };
    let steps = 12;
    let mut pts = Vec::with_capacity(segs * steps + 1);
    for i in 0..segs as isize {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for s in 0..steps {
            let t = s as f64 / steps as f64;
            let (t2, t3) = (t * t, t * t * t);
            let f = |a: f64, b: f64, c: f64, d: f64| {
                0.5 * ((2.0 * b) + (-a + c) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2 + (-a + 3.0 * b - 3.0 * c + d) * t3)
            };
            pts.push(V2::new(f(p0.x, p1.x, p2.x, p3.x), f(p0.y, p1.y, p2.y, p3.y)));
        }
    }
    pts.push(if closed { fit[0] } else { fit[n - 1] });
    pts
}

/// 3 noktadan geçen çember (merkez, yarıçap)
pub fn circle_from_3(a: V2, b: V2, c: V2) -> Option<(V2, f64)> {
    let d = 2.0 * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
    if d.abs() < 1e-14 {
        return None;
    }
    let a2 = a.dot(a);
    let b2 = b.dot(b);
    let c2 = c.dot(c);
    let ux = (a2 * (b.y - c.y) + b2 * (c.y - a.y) + c2 * (a.y - b.y)) / d;
    let uy = (a2 * (c.x - b.x) + b2 * (a.x - c.x) + c2 * (b.x - a.x)) / d;
    let center = V2::new(ux, uy);
    Some((center, center.dist(a)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nurbs_endpoints() {
        let pts = nurbs_points(
            3,
            &[0., 0., 0., 0., 1., 1., 1., 1.],
            &[V2::new(0., 0.), V2::new(1., 2.), V2::new(3., 2.), V2::new(4., 0.)],
            &[],
            0.01,
        );
        assert!(pts[0].x.abs() < 1e-9);
        assert!((pts.last().unwrap().x - 4.0).abs() < 1e-9);
    }
    #[test]
    fn bulge_half_circle() {
        let mut out = vec![V2::new(0., 0.)];
        bulge_arc(V2::new(0., 0.), V2::new(10., 0.), 1.0, 0.01, &mut out);
        let min_y = out.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        assert!((min_y + 5.0).abs() < 0.01);
    }
    #[test]
    fn three_point_circle() {
        let (c, r) = circle_from_3(V2::new(1., 0.), V2::new(0., 1.), V2::new(-1., 0.)).unwrap();
        assert!(c.len() < 1e-9 && (r - 1.0).abs() < 1e-9);
    }
}
