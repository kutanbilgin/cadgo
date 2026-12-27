//! 3B tel kafes üretimi: gerçek Z değerleri, kalınlık (thickness),
//! 3B yüzler, ağlar ve 3B çoklu çizgilerden.
//!
//! Çıktı: [x1,y1,z1,x2,y2,z2, ...] f32 dizisi + renkler.

use crate::colors::*;
use crate::curves::*;
use crate::geom::*;
use crate::model::*;
use crate::scene::{estimate_extents, polyline_points, spline_points};

pub struct Wire {
    pub segs: Vec<f64>,
    pub colors: Vec<u32>,
    pub min: V3,
    pub max: V3,
    /// Çizimde gerçek 3B veri var mı (Z, kalınlık, 3B yüz)?
    pub has_3d: bool,
}

struct B<'a> {
    doc: &'a Document,
    w: Wire,
    tol: f64,
    budget: usize,
}

const BUDGET: usize = 4_000_000;

pub fn build_wire(doc: &Document) -> Wire {
    let est = estimate_extents(doc);
    let tol = if est.is_empty() { 0.1 } else { est.diagonal() * 1e-4 };
    let mut b = B {
        doc,
        w: Wire { segs: vec![], colors: vec![], min: V3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY), max: V3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY), has_3d: false },
        tol,
        budget: BUDGET,
    };
    for e in &doc.entities {
        b.entity(e, &M3::IDENTITY, "0", FOREGROUND, 0, false);
    }
    b.w
}

impl<'a> B<'a> {
    fn seg(&mut self, a: V3, c: V3, color: u32) {
        if self.budget == 0 {
            return;
        }
        let ok = |p: V3| p.x.is_finite() && p.y.is_finite() && p.z.is_finite() && p.x.abs() < 1e12 && p.y.abs() < 1e12 && p.z.abs() < 1e12;
        if !ok(a) || !ok(c) {
            return;
        }
        self.budget -= 1;
        for p in [a, c] {
            self.w.segs.extend_from_slice(&[p.x, p.y, p.z]);
            self.w.min = V3::new(self.w.min.x.min(p.x), self.w.min.y.min(p.y), self.w.min.z.min(p.z));
            self.w.max = V3::new(self.w.max.x.max(p.x), self.w.max.y.max(p.y), self.w.max.z.max(p.z));
        }
        self.w.colors.push(color);
    }

    /// OCS düzleminde 2B noktalar: kalınlıkla birlikte 3B'ye kaldır
    fn poly(&mut self, pts: &[V2], z: f64, m: &M3, color: u32, thickness: f64, ext: V3, closed: bool) {
        if pts.len() < 2 {
            return;
        }
        let up = ext.norm().mul(thickness);
        let lift: Vec<V3> = pts.iter().map(|p| m.apply(V3::from2(*p, z))).collect();
        let n = lift.len();
        let segs = if closed { n } else { n - 1 };
        for i in 0..segs {
            self.seg(lift[i], lift[(i + 1) % n], color);
        }
        if thickness != 0.0 {
            self.w.has_3d = true;
            let upw = m.apply_vec(up);
            let top: Vec<V3> = lift.iter().map(|p| p.add(upw)).collect();
            for i in 0..segs {
                self.seg(top[i], top[(i + 1) % n], color);
            }
            // dikey kenarlar: köşelerde (en fazla 64 tane)
            let step = (n / 64).max(1);
            let mut i = 0;
            while i < n {
                self.seg(lift[i], top[i], color);
                i += step;
            }
            if (n - 1) % step != 0 {
                self.seg(lift[n - 1], top[n - 1], color);
            }
        }
    }

    fn color(&self, e: &Entity, layer: &str, block_color: u32) -> u32 {
        if let Some(tc) = e.c.true_color {
            return true_color_to_argb(tc);
        }
        match e.c.aci {
            BY_BLOCK => block_color,
            a if a == BY_LAYER || !(0..=256).contains(&a) => self.doc.layer_argb(layer),
            a => aci_to_argb(a),
        }
    }

    fn entity(&mut self, e: &Entity, m: &M3, parent_layer: &str, block_color: u32, depth: u32, nested: bool) {
        if e.c.invisible || depth > 16 {
            return;
        }
        let layer = if e.c.layer == "0" && nested { parent_layer.to_string() } else { e.c.layer.clone() };
        if let Some(l) = self.doc.layers.get(&layer) {
            if !l.visible() {
                return;
            }
        }
        let color = self.color(e, &layer, block_color);
        let ext = e.c.extrusion;
        let om = if e.uses_ocs() { m.mul(&M3::ocs(ext)) } else { *m };
        let th = e.c.thickness;
        let tol = self.tol;
        match &e.g {
            Geom::Line { a, b } => {
                if a.z != 0.0 || b.z != 0.0 {
                    self.w.has_3d = true;
                }
                self.seg(m.apply(*a), m.apply(*b), color);
                if th != 0.0 {
                    self.w.has_3d = true;
                    let up = m.apply_vec(ext.norm().mul(th));
                    let (pa, pb) = (m.apply(*a), m.apply(*b));
                    self.seg(pa.add(up), pb.add(up), color);
                    self.seg(pa, pa.add(up), color);
                    self.seg(pb, pb.add(up), color);
                }
            }
            Geom::Circle { c, r } => {
                if c.z != 0.0 {
                    self.w.has_3d = true;
                }
                self.poly(&circle_points(c.xy(), *r, tol), c.z, &om, color, th, V3::Z, false)
            }
            Geom::Arc { c, r, start, end } => {
                if c.z != 0.0 {
                    self.w.has_3d = true;
                }
                self.poly(&arc_points(c.xy(), *r, *start, *end, tol, true), c.z, &om, color, th, V3::Z, false)
            }
            Geom::Ellipse { c, major, ratio, start, end } => {
                let pts = ellipse_points(c.xy(), major.xy(), *ratio, *start, *end, tol, true);
                self.poly(&pts, c.z, m, color, 0.0, V3::Z, false)
            }
            Geom::Polyline(p) => {
                if p.mesh_m > 0 && p.mesh_n > 0 {
                    self.w.has_3d = true;
                    let (mc, nc) = (p.mesh_m as usize, p.mesh_n as usize);
                    if p.verts.len() < mc * nc {
                        return;
                    }
                    for i in 0..mc {
                        for j in 0..nc {
                            let a = m.apply(p.verts[i * nc + j].p);
                            if j + 1 < nc || p.mesh_closed_n {
                                self.seg(a, m.apply(p.verts[i * nc + (j + 1) % nc].p), color);
                            }
                            if i + 1 < mc || p.mesh_closed_m {
                                self.seg(a, m.apply(p.verts[((i + 1) % mc) * nc + j].p), color);
                            }
                        }
                    }
                    return;
                }
                if !p.faces.is_empty() {
                    self.w.has_3d = true;
                    for f in &p.faces {
                        let idx: Vec<i32> = f.iter().copied().filter(|v| *v != 0).collect();
                        for k in 0..idx.len() {
                            let (a, b) = (idx[k], idx[(k + 1) % idx.len()]);
                            if a < 0 {
                                continue;
                            }
                            let (ia, ib) = (a.unsigned_abs() as usize, b.unsigned_abs() as usize);
                            if ia == 0 || ib == 0 || ia > p.verts.len() || ib > p.verts.len() {
                                continue;
                            }
                            self.seg(m.apply(p.verts[ia - 1].p), m.apply(p.verts[ib - 1].p), color);
                        }
                    }
                    return;
                }
                if p.is3d {
                    self.w.has_3d = true;
                    let n = p.verts.len();
                    let segs = if p.closed { n } else { n.saturating_sub(1) };
                    for i in 0..segs {
                        self.seg(m.apply(p.verts[i].p), m.apply(p.verts[(i + 1) % n].p), color);
                    }
                    return;
                }
                if p.elevation != 0.0 {
                    self.w.has_3d = true;
                }
                let pts = polyline_points(p, tol);
                self.poly(&pts, p.elevation, &om, color, th, V3::Z, false);
            }
            Geom::Spline(s) => {
                let pts = spline_points(s, tol);
                let z = s.ctrl.first().map(|p| p.z).unwrap_or(0.0);
                self.poly(&pts, z, m, color, 0.0, V3::Z, false);
            }
            Geom::Solid { pts, filled, invisible_edges, .. } => {
                if !*filled {
                    self.w.has_3d = true;
                    let p: Vec<V3> = pts.iter().map(|q| m.apply(*q)).collect();
                    for k in 0..4 {
                        if invisible_edges & (1 << k) == 0 {
                            self.seg(p[k], p[(k + 1) % 4], color);
                        }
                    }
                } else {
                    let p2 = [pts[0].xy(), pts[1].xy(), pts[3].xy(), pts[2].xy()];
                    self.poly(&p2, pts[0].z, &om, color, th, V3::Z, true);
                }
            }
            Geom::Point { p } => {
                let q = om.apply(*p);
                let d = tol * 20.0;
                self.seg(q.sub(V3::new(d, 0.0, 0.0)), q.add(V3::new(d, 0.0, 0.0)), color);
                self.seg(q.sub(V3::new(0.0, d, 0.0)), q.add(V3::new(0.0, d, 0.0)), color);
            }
            Geom::Insert(ins) => {
                let b = match self.doc.blocks.get(&ins.block) {
                    Some(b) if !b.is_xref() => b,
                    _ => return,
                };
                if ins.insert.z != 0.0 {
                    self.w.has_3d = true;
                }
                let rows = ins.rows.clamp(1, 200);
                let cols = ins.cols.clamp(1, 200);
                for r in 0..rows {
                    for c in 0..cols {
                        let off = M2::rotate(ins.rotation).apply_vec(V2::new(c as f64 * ins.col_spacing, r as f64 * ins.row_spacing));
                        let local = M3::translate(ins.insert.add(V3::new(off.x, off.y, 0.0)))
                            .mul(&M3::rotate_z(ins.rotation))
                            .mul(&M3::scale(V3::new(ins.sx, ins.sy, ins.sz)))
                            .mul(&M3::translate(b.base.mul(-1.0)));
                        let full = om.mul(&local);
                        for ce in &b.entities {
                            self.entity(ce, &full, &layer, color, depth + 1, true);
                        }
                    }
                }
            }
            Geom::Dimension(d) => {
                if let Some(b) = self.doc.blocks.get(&d.block) {
                    for ce in &b.entities {
                        self.entity(ce, m, &layer, color, depth + 1, true);
                    }
                }
            }
            Geom::Hatch(h) => {
                // 3B görünümde taramaların yalnızca sınırları gösterilir
                for l in &h.loops {
                    self.poly(&l.pts, h.elevation, &om, color, 0.0, V3::Z, true);
                }
            }
            Geom::Leader { verts, .. } => {
                for w in verts.windows(2) {
                    self.seg(m.apply(w[0]), m.apply(w[1]), color);
                }
            }
            // Metinler 3B tel kafeste gösterilmez
            _ => {}
        }
    }
}

/// Tel kafesi ikili biçime kodlar: "CG3D", min, max, has3d, n, sonra
/// her segment için 6 f32 (merkeze göre) ve n renk.
pub fn encode_wire(w: &Wire) -> Vec<u8> {
    let mut out = Vec::with_capacity(32 + w.segs.len() * 4 + w.colors.len() * 4);
    out.extend_from_slice(b"CG3D");
    let (min, max) = if w.colors.is_empty() { (V3::ZERO, V3::new(1.0, 1.0, 1.0)) } else { (w.min, w.max) };
    let c = min.add(max).mul(0.5);
    for v in [min.x, min.y, min.z, max.x, max.y, max.z] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(&(w.has_3d as u32).to_le_bytes());
    out.extend_from_slice(&(w.colors.len() as u32).to_le_bytes());
    for p in w.segs.chunks_exact(3) {
        out.extend_from_slice(&((p[0] - c.x) as f32).to_le_bytes());
        out.extend_from_slice(&((p[1] - c.y) as f32).to_le_bytes());
        out.extend_from_slice(&((p[2] - c.z) as f32).to_le_bytes());
    }
    for col in &w.colors {
        out.extend_from_slice(&col.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thickness_extrudes() {
        let mut d = Document::new_drawing();
        let mut e = Entity::new(Geom::Circle { c: V3::ZERO, r: 1.0 });
        e.c.thickness = 3.0;
        d.entities.push(e);
        let w = build_wire(&d);
        assert!(w.has_3d);
        assert!((w.max.z - 3.0).abs() < 1e-9);
    }
}
