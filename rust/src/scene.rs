//! Modeli çizilebilir sahneye dönüştürür ve Flutter'a gönderilecek ikili
//! tampona kodlar.

use crate::colors::*;
use crate::curves::*;
use crate::geom::*;
use crate::model::*;
use crate::text::mtext_to_plain;
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub(crate) struct Ctx {
    pub m: M2,
    pub layer_idx: usize,
    pub has_parent: bool,
    pub block_color: u32,
    pub block_lt: usize, // linetype indeksi (usize::MAX = continuous)
    pub key_parent: usize, // ebeveyn görünürlük anahtarı (usize::MAX yok)
    pub depth: u32,
}

pub struct FillRaw {
    pub color: u32,
    pub key: usize,
    pub rings: Vec<Vec<f64>>,
    pub alpha: f32,
}

#[derive(Clone)]
pub struct TextItem {
    pub text: String,
    pub basis: M2,
    pub h_anchor: f32,
    pub v_mode: u8, // 0 baseline,1 bottom,2 middle,3 top,4 blockTop,5 blockMiddle,6 blockBottom
    pub wrap: f32,
    pub fit: f32,
    pub spacing: f32,
    pub color: u32,
    pub key: usize,
    pub bbox: BBox,
    pub world_h: f64,
}

struct XRaw {
    color: u32,
    key: usize,
    base: V2,
    dir: V2,
    ray: bool,
}

pub struct SceneBuilder<'a> {
    pub doc: &'a Document,
    layer_names: Vec<String>,
    layer_index: HashMap<String, usize>,
    keys: Vec<Vec<usize>>,
    key_index: HashMap<Vec<usize>, usize>,
    pub lines: HashMap<(usize, u32), Vec<f64>>,
    pub points: HashMap<(usize, u32), Vec<f64>>,
    pub fills: Vec<FillRaw>,
    pub texts: Vec<TextItem>,
    xlines: Vec<XRaw>,
    pub ext: BBox,
    tol: f64,
    pub segment_total: usize,
    lt_cache: HashMap<String, Option<Vec<f64>>>,
}

const MAX_DEPTH: u32 = 24;
const SEGMENT_BUDGET: usize = 30_000_000;

/// Çizilebilir koordinat: sonlu ve makul büyüklükte.
#[inline]
fn sane(p: V2) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.x.abs() < 1e12 && p.y.abs() < 1e12
}

impl<'a> SceneBuilder<'a> {
    pub fn new(doc: &'a Document) -> SceneBuilder<'a> {
        let mut b = SceneBuilder {
            doc,
            layer_names: vec![],
            layer_index: HashMap::new(),
            keys: vec![],
            key_index: HashMap::new(),
            lines: HashMap::new(),
            points: HashMap::new(),
            fills: vec![],
            texts: vec![],
            xlines: vec![],
            ext: BBox::EMPTY,
            tol: 0.01,
            segment_total: 0,
            lt_cache: HashMap::new(),
        };
        for l in doc.layers.iter() {
            b.layer_idx(&l.name);
        }
        let est = estimate_extents(doc);
        let diag = if est.is_empty() { 1000.0 } else { est.diagonal().max(1e-6) };
        b.tol = diag * 2e-5;
        b
    }

    pub fn with_tolerance(mut self, tol: f64) -> Self {
        self.tol = tol;
        self
    }

    fn layer_idx(&mut self, name: &str) -> usize {
        let k = name.to_uppercase();
        if let Some(i) = self.layer_index.get(&k) {
            return *i;
        }
        self.layer_names.push(name.to_string());
        let i = self.layer_names.len() - 1;
        self.layer_index.insert(k, i);
        i
    }

    fn key_for(&mut self, parent: usize, layer: usize) -> usize {
        let mut v = if parent == usize::MAX { vec![] } else { self.keys[parent].clone() };
        if !v.contains(&layer) {
            v.push(layer);
            v.sort_unstable();
        }
        if let Some(i) = self.key_index.get(&v) {
            return *i;
        }
        self.keys.push(v.clone());
        let i = self.keys.len() - 1;
        self.key_index.insert(v, i);
        i
    }

    pub(crate) fn root_ctx() -> Ctx {
        Ctx { m: M2::IDENTITY, layer_idx: 0, has_parent: false, block_color: FOREGROUND, block_lt: usize::MAX, key_parent: usize::MAX, depth: 0 }
    }

    /// Tüm model alanını üretir.
    pub fn build_all(&mut self) {
        let doc = self.doc;
        for e in &doc.entities {
            self.emit(e, Self::root_ctx());
        }
        self.finish_xlines();
    }

    fn eff_layer(&self, e: &Entity, ctx: &Ctx) -> String {
        if e.c.layer == "0" && ctx.has_parent {
            self.layer_names[ctx.layer_idx].clone()
        } else {
            e.c.layer.clone()
        }
    }

    fn resolve_color(&self, e: &Entity, ctx: &Ctx, eff: &str) -> u32 {
        if let Some(tc) = e.c.true_color {
            return true_color_to_argb(tc);
        }
        match e.c.aci {
            BY_BLOCK => ctx.block_color,
            a if a == BY_LAYER || a < 0 || a > 256 => self.doc.layer_argb(eff),
            a => aci_to_argb(a),
        }
    }

    fn resolve_lt_name(&self, e: &Entity, ctx: &Ctx, eff: &str) -> String {
        let n = e.c.linetype.to_uppercase();
        if n == "BYLAYER" {
            self.doc.layers.get(eff).map(|l| l.linetype.clone()).unwrap_or_default()
        } else if n == "BYBLOCK" {
            if ctx.block_lt == usize::MAX {
                "CONTINUOUS".into()
            } else {
                self.doc.linetypes.items[ctx.block_lt].name.clone()
            }
        } else {
            e.c.linetype.clone()
        }
    }

    fn pattern(&mut self, e: &Entity, ctx: &Ctx, eff: &str) -> Option<Vec<f64>> {
        let name = self.resolve_lt_name(e, ctx, eff);
        let base = if let Some(c) = self.lt_cache.get(&name.to_uppercase()) {
            c.clone()
        } else {
            let v = self.doc.linetypes.get(&name).filter(|l| !l.is_continuous()).map(|l| l.pattern.clone());
            self.lt_cache.insert(name.to_uppercase(), v.clone());
            v
        }?;
        let s = self.doc.lt_scale * e.c.lt_scale;
        if s <= 0.0 {
            return None;
        }
        Some(base.iter().map(|p| p * s).collect())
    }

    // ---------------------------------------------------------- çıktı
    fn emit_poly(&mut self, pts: &[V2], m: &M2, color: u32, key: usize, pattern: Option<&[f64]>, closed: bool) {
        if pts.len() < 2 || self.segment_total > SEGMENT_BUDGET {
            return;
        }
        // Sonlu olmayan ya da aşırı büyük koordinatlar (bozuk dosya) GPU
        // çizicisini çökertebilir: o noktalarda çizgiyi böl, noktayı atla.
        let q: Vec<V2> = pts.iter().map(|p| m.apply(*p)).collect();
        if !q.iter().all(|p| sane(*p)) {
            let mut run: Vec<V2> = vec![];
            for p in q.iter().chain(std::iter::once(&V2::new(f64::NAN, 0.0))) {
                if sane(*p) {
                    run.push(*p);
                } else {
                    if run.len() >= 2 {
                        self.emit_poly(&run, &M2::IDENTITY, color, key, pattern, false);
                    }
                    run.clear();
                }
            }
            return;
        }
        let mut w: Vec<f64> = Vec::with_capacity((pts.len() + 1) * 2);
        for p in &q {
            w.push(p.x);
            w.push(p.y);
            self.ext.add(p.x, p.y);
        }
        if closed {
            w.push(w[0]);
            w.push(w[1]);
        }
        let buf = self.lines.entry((key, color)).or_default();
        if let Some(pat) = pattern {
            if let Some(n) = dash(&w, pat, buf) {
                self.segment_total += n;
                return;
            }
        }
        let count = w.len() / 2;
        for i in 0..count - 1 {
            buf.extend_from_slice(&[w[i * 2], w[i * 2 + 1], w[i * 2 + 2], w[i * 2 + 3]]);
        }
        self.segment_total += count - 1;
    }

    fn emit_point(&mut self, p: V2, m: &M2, color: u32, key: usize) {
        let q = m.apply(p);
        if !sane(q) {
            return;
        }
        self.ext.add(q.x, q.y);
        self.points.entry((key, color)).or_default().extend_from_slice(&[q.x, q.y]);
    }

    fn emit_fill(&mut self, rings: &[Vec<V2>], m: &M2, color: u32, key: usize, alpha: f32) {
        let mut out = vec![];
        for r in rings {
            if r.len() < 3 {
                continue;
            }
            if !r.iter().all(|p| sane(m.apply(*p))) {
                continue;
            }
            let mut w = Vec::with_capacity(r.len() * 2);
            for p in r {
                let q = m.apply(*p);
                w.push(q.x);
                w.push(q.y);
                self.ext.add(q.x, q.y);
            }
            out.push(w);
        }
        if !out.is_empty() {
            self.fills.push(FillRaw { color, key, rings: out, alpha });
        }
    }

    // ---------------------------------------------------------- nesneler
    pub(crate) fn emit(&mut self, e: &Entity, ctx: Ctx) {
        if e.c.invisible {
            return;
        }
        if let Geom::Unsupported { .. } = e.g {
            return;
        }
        let eff = self.eff_layer(e, &ctx);
        let li = self.layer_idx(&eff);
        let key = self.key_for(ctx.key_parent, li);
        let color = self.resolve_color(e, &ctx, &eff);
        let m = if e.uses_ocs() && !e.c.extrusion.is_default_extrusion() { ctx.m.mul(&M2::ocs(e.c.extrusion)) } else { ctx.m };
        let sc = m.scale_factor();
        let tol = if sc > 0.0 { self.tol / sc } else { self.tol };
        match &e.g {
            Geom::Line { a, b } => {
                let pat = self.pattern(e, &ctx, &eff);
                self.emit_poly(&[a.xy(), b.xy()], &ctx.m, color, key, pat.as_deref(), false);
            }
            Geom::Circle { c, r } => {
                let pat = self.pattern(e, &ctx, &eff);
                self.emit_poly(&circle_points(c.xy(), *r, tol), &m, color, key, pat.as_deref(), false);
            }
            Geom::Arc { c, r, start, end } => {
                let pat = self.pattern(e, &ctx, &eff);
                self.emit_poly(&arc_points(c.xy(), *r, *start, *end, tol, true), &m, color, key, pat.as_deref(), false);
            }
            Geom::Ellipse { c, major, ratio, start, end } => {
                let pat = self.pattern(e, &ctx, &eff);
                let pts = ellipse_points(c.xy(), major.xy(), *ratio, *start, *end, tol, true);
                self.emit_poly(&pts, &ctx.m, color, key, pat.as_deref(), false);
            }
            Geom::Polyline(p) => self.emit_polyline(e, p, &ctx, &m, color, key, &eff, tol),
            Geom::Spline(s) => {
                let pts = spline_points(s, tol);
                let pat = self.pattern(e, &ctx, &eff);
                self.emit_poly(&pts, &ctx.m, color, key, pat.as_deref(), false);
            }
            Geom::Point { p } => self.emit_point(p.xy(), &m, color, key),
            Geom::Solid { pts, filled, .. } => {
                let c: Vec<V2> = pts.iter().map(|p| p.xy()).collect();
                if *filled {
                    self.emit_fill(&[vec![c[0], c[1], c[3], c[2]]], &m, color, key, 1.0);
                } else {
                    self.emit_poly(&[c[0], c[1], c[2], c[3]], &ctx.m, color, key, None, true);
                }
            }
            Geom::Text(t) => self.emit_text(t, &m, color, key),
            Geom::MText(t) => self.emit_mtext(t, &ctx.m, color, key),
            Geom::Insert(ins) => {
                for a in &ins.attribs {
                    self.emit(a, ctx);
                }
                let doc = self.doc;
                let b = match doc.blocks.get(&ins.block) {
                    Some(b) if !b.is_xref() => b,
                    _ => return,
                };
                if ctx.depth >= MAX_DEPTH {
                    return;
                }
                let lt_idx = self.block_lt_index(e, &ctx, &eff);
                let rows = ins.rows.clamp(1, 1000);
                let cols = ins.cols.clamp(1, 1000);
                for r in 0..rows {
                    for c in 0..cols {
                        let rot = M2::rotate(ins.rotation);
                        let off = rot.apply_vec(V2::new(c as f64 * ins.col_spacing, r as f64 * ins.row_spacing));
                        let local = M2::translate(ins.insert.x + off.x, ins.insert.y + off.y)
                            .mul(&rot)
                            .mul(&M2::scale(ins.sx, ins.sy))
                            .mul(&M2::translate(-b.base.x, -b.base.y));
                        let child = Ctx { m: m.mul(&local), layer_idx: li, has_parent: true, block_color: color, block_lt: lt_idx, key_parent: key, depth: ctx.depth + 1 };
                        for ce in &b.entities {
                            self.emit(ce, child);
                        }
                    }
                }
            }
            Geom::Dimension(d) => {
                let doc = self.doc;
                if let Some(b) = doc.blocks.get(&d.block) {
                    if ctx.depth < MAX_DEPTH {
                        let lt_idx = self.block_lt_index(e, &ctx, &eff);
                        let child = Ctx { m: ctx.m, layer_idx: li, has_parent: true, block_color: color, block_lt: lt_idx, key_parent: key, depth: ctx.depth + 1 };
                        for ce in &b.entities {
                            self.emit(ce, child);
                        }
                    }
                }
            }
            Geom::Leader { verts, arrow, spline } => {
                let v2: Vec<V2> = verts.iter().map(|v| v.xy()).collect();
                if v2.len() < 2 {
                    return;
                }
                let pts = if *spline { fit_points_curve(&v2, false) } else { v2.clone() };
                self.emit_poly(&pts, &ctx.m, color, key, None, false);
                if *arrow {
                    let (p0, p1) = (v2[0], v2[1]);
                    let len = p0.dist(p1);
                    if len > 0.0 {
                        let size = (len * 0.3).min(self.tol * 2000.0);
                        let dir = p1.sub(p0).norm();
                        let base = p0.add(dir.mul(size));
                        let n = dir.perp().mul(size / 6.0);
                        self.emit_fill(&[vec![p0, base.add(n), base.sub(n)]], &ctx.m, color, key, 1.0);
                    }
                }
            }
            Geom::XLine { base, dir, ray } => {
                let b = ctx.m.apply(base.xy());
                let d = ctx.m.apply_vec(dir.xy()).norm();
                self.xlines.push(XRaw { color, key, base: b, dir: d, ray: *ray });
            }
            Geom::Hatch(h) => self.emit_hatch(h, &m, color, key),
            Geom::Image { boundary, wipeout } => {
                if !*wipeout {
                    let pts: Vec<V2> = boundary.iter().map(|p| p.xy()).collect();
                    self.emit_poly(&pts, &ctx.m, color, key, None, false);
                }
            }
            Geom::Unsupported { .. } => {}
        }
    }

    fn block_lt_index(&self, e: &Entity, ctx: &Ctx, eff: &str) -> usize {
        let n = self.resolve_lt_name(e, ctx, eff);
        self.doc.linetypes.position(&n).unwrap_or(usize::MAX)
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_polyline(&mut self, e: &Entity, p: &PolyData, ctx: &Ctx, m: &M2, color: u32, key: usize, eff: &str, tol: f64) {
        let mm = if p.is3d { ctx.m } else { *m };
        if p.mesh_m > 0 && p.mesh_n > 0 {
            let (mc, nc) = (p.mesh_m as usize, p.mesh_n as usize);
            if p.verts.len() < mc * nc {
                return;
            }
            for i in 0..mc {
                let row: Vec<V2> = (0..nc).map(|j| p.verts[i * nc + j].p.xy()).collect();
                self.emit_poly(&row, &mm, color, key, None, p.mesh_closed_n);
            }
            for j in 0..nc {
                let col: Vec<V2> = (0..mc).map(|i| p.verts[i * nc + j].p.xy()).collect();
                self.emit_poly(&col, &mm, color, key, None, p.mesh_closed_m);
            }
            return;
        }
        if !p.faces.is_empty() {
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
                    self.emit_poly(&[p.verts[ia - 1].p.xy(), p.verts[ib - 1].p.xy()], &mm, color, key, None, false);
                }
            }
            return;
        }
        if p.verts.is_empty() {
            return;
        }
        if p.verts.len() == 1 {
            self.emit_point(p.verts[0].p.xy(), &mm, color, key);
            return;
        }
        let has_width = !p.is3d && (p.const_width > 0.0 || p.verts.iter().any(|v| v.sw > 0.0 || v.ew > 0.0));
        if has_width {
            self.emit_wide(p, &mm, color, key, tol);
            return;
        }
        let pts = polyline_points(p, tol);
        let pat = self.pattern(e, ctx, eff);
        self.emit_poly(&pts, &mm, color, key, pat.as_deref(), false);
    }

    fn emit_wide(&mut self, p: &PolyData, m: &M2, color: u32, key: usize, tol: f64) {
        let vs = &p.verts;
        let seg_count = if p.closed { vs.len() } else { vs.len() - 1 };
        for i in 0..seg_count {
            let a = vs[i];
            let b = vs[(i + 1) % vs.len()];
            let w0 = if p.const_width > 0.0 { p.const_width } else { a.sw };
            let w1 = if p.const_width > 0.0 { p.const_width } else { a.ew };
            let mut sub = vec![a.p.xy()];
            bulge_arc(a.p.xy(), b.p.xy(), a.bulge, tol, &mut sub);
            let total: f64 = sub.windows(2).map(|s| s[0].dist(s[1])).sum();
            if total == 0.0 {
                continue;
            }
            if w0 == 0.0 && w1 == 0.0 {
                self.emit_poly(&sub, m, color, key, None, false);
                continue;
            }
            let mut acc = 0.0;
            let mut left = vec![];
            let mut right = vec![];
            for k in 0..sub.len() {
                let t = acc / total;
                let w = (w0 + (w1 - w0) * t) / 2.0;
                let mut dir = if k < sub.len() - 1 { sub[k + 1].sub(sub[k]).norm() } else { sub[k].sub(sub[k - 1]).norm() };
                if k > 0 && k < sub.len() - 1 {
                    dir = sub[k].sub(sub[k - 1]).norm().add(dir).norm();
                }
                let n = dir.perp().mul(w);
                left.push(sub[k].add(n));
                right.push(sub[k].sub(n));
                if k < sub.len() - 1 {
                    acc += sub[k + 1].dist(sub[k]);
                }
            }
            right.reverse();
            left.extend(right);
            self.emit_fill(&[left], m, color, key, 1.0);
        }
    }

    fn emit_text(&mut self, t: &TextData, m: &M2, color: u32, key: usize) {
        if t.text.trim().is_empty() || t.height <= 0.0 {
            return;
        }
        let h = t.height;
        let wf = if t.width_factor <= 0.0 { 1.0 } else { t.width_factor };
        let mut origin = t.insert.xy();
        let mut rot = t.rotation;
        let mut h_anchor = 0.0f32;
        let mut v_mode = 0u8;
        let mut fit = 0.0f32;
        let use_align = (t.halign != HAlign::Left || t.valign != VAlign::Baseline) && t.align_pt.is_some();
        if use_align {
            let ap = t.align_pt.unwrap().xy();
            origin = ap;
            match t.halign {
                HAlign::Center => h_anchor = 0.5,
                HAlign::Right => h_anchor = 1.0,
                HAlign::Middle => {
                    h_anchor = 0.5;
                    v_mode = 2;
                }
                HAlign::Aligned | HAlign::Fit => {
                    let d = ap.sub(t.insert.xy());
                    if d.len() > 0.0 {
                        origin = t.insert.xy();
                        rot = d.angle();
                        fit = (d.len() / (h * wf)) as f32;
                    }
                }
                HAlign::Left => {}
            }
            if t.halign != HAlign::Middle {
                v_mode = match t.valign {
                    VAlign::Bottom => 1,
                    VAlign::Middle => 2,
                    VAlign::Top => 3,
                    VAlign::Baseline => 0,
                };
            }
        }
        let sx = if t.mirror_x { -1.0 } else { 1.0 };
        let sy = if t.mirror_y { -1.0 } else { 1.0 };
        let shear = t.oblique.tan();
        let local = M2::translate(origin.x, origin.y).mul(&M2::rotate(rot)).mul(&M2 { a: h * wf * sx, b: 0.0, c: h * shear * sx, d: h * sy, e: 0.0, f: 0.0 });
        let basis = m.mul(&local);
        let wh = h * m.scale_factor();
        self.add_text(t.text.clone(), basis, h_anchor, v_mode, 0.0, fit, 1.0, color, key, wh);
    }

    fn emit_mtext(&mut self, t: &MTextData, m: &M2, color: u32, key: usize) {
        let text = mtext_to_plain(&t.text).trim_end().to_string();
        if text.trim().is_empty() || t.height <= 0.0 {
            return;
        }
        let h = t.height;
        let att = t.attachment.clamp(1, 9);
        let col = (att - 1) % 3;
        let row = (att - 1) / 3;
        let wf = self.doc.styles.get(&t.style).map(|s| s.width_factor).filter(|w| *w > 0.0).unwrap_or(1.0);
        let local = M2::translate(t.insert.x, t.insert.y).mul(&M2::rotate(t.rotation)).mul(&M2 { a: h * wf, b: 0.0, c: 0.0, d: h, e: 0.0, f: 0.0 });
        let basis = m.mul(&local);
        let wrap = if t.width > 0.0 { (t.width / (h * wf)) as f32 } else { 0.0 };
        self.add_text(text, basis, col as f32 * 0.5, 4 + row as u8, wrap, 0.0, t.line_spacing as f32, color, key, h * m.scale_factor());
    }

    #[allow(clippy::too_many_arguments)]
    fn add_text(&mut self, text: String, basis: M2, h_anchor: f32, v_mode: u8, wrap: f32, fit: f32, spacing: f32, color: u32, key: usize, world_h: f64) {
        let lines: Vec<&str> = text.split('\n').collect();
        let max_len = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f64;
        let mut w = if fit > 0.0 { fit as f64 } else { max_len * 0.9 };
        if wrap > 0.0 && w > wrap as f64 {
            w = wrap as f64;
        }
        let sp = if spacing <= 0.0 { 1.0 } else { spacing as f64 };
        let hh = lines.len() as f64 * 1.7 * sp + 1.0;
        let x0 = -(h_anchor as f64) * w;
        let x1 = x0 + w;
        let (mut y0, mut y1) = match v_mode {
            4 => (-hh, 1.0),
            5 => (-hh / 2.0 - 1.0, hh / 2.0 + 1.0),
            6 => (-1.0, hh),
            _ => (-1.0, 2.0),
        };
        if wrap > 0.0 {
            y0 -= hh * 2.0;
            y1 += hh * 2.0;
        }
        let mut bb = BBox::EMPTY;
        for p in [V2::new(x0, y0), V2::new(x1, y0), V2::new(x1, y1), V2::new(x0, y1)] {
            bb.add_pt(basis.apply(p));
        }
        if bb.is_empty() || !sane(V2::new(bb.min_x, bb.min_y)) || !sane(V2::new(bb.max_x, bb.max_y)) || !(world_h.is_finite() && world_h > 0.0) {
            return;
        }
        self.ext.add_box(&bb);
        self.texts.push(TextItem { text, basis, h_anchor, v_mode, wrap, fit, spacing: sp as f32, color, key, bbox: bb, world_h });
    }

    fn emit_hatch(&mut self, h: &HatchData, m: &M2, color: u32, key: usize) {
        if h.loops.is_empty() {
            return;
        }
        let rings: Vec<Vec<V2>> = h.loops.iter().map(|l| l.pts.clone()).collect();
        if h.solid || h.gradient {
            let c = if h.gradient { h.grad1.unwrap_or(color) } else { color };
            self.emit_fill(&rings, m, c, key, 1.0);
            return;
        }
        if h.lines.is_empty() {
            self.emit_fill(&rings, m, color, key, 0.25);
            return;
        }
        let mut bb = BBox::EMPTY;
        for r in &rings {
            for p in r {
                bb.add_pt(*p);
            }
        }
        if bb.is_empty() {
            return;
        }
        let corners = [V2::new(bb.min_x, bb.min_y), V2::new(bb.max_x, bb.min_y), V2::new(bb.max_x, bb.max_y), V2::new(bb.min_x, bb.max_y)];
        let mut edges: Vec<(V2, V2)> = vec![];
        for r in &rings {
            for i in 0..r.len() {
                edges.push((r[i], r[(i + 1) % r.len()]));
            }
        }
        let mut estimate = 0.0;
        for pl in &h.lines {
            let d = V2::polar(pl.angle, 1.0);
            let step = pl.offset.dot(d.perp()).abs();
            if step > 1e-12 {
                estimate += bb.diagonal() / step;
            }
        }
        if estimate > 20000.0 {
            self.emit_fill(&rings, m, color, key, 0.3);
            return;
        }
        let mut segs: Vec<(V2, V2)> = vec![];
        'outer: for pl in &h.lines {
            let d = V2::polar(pl.angle, 1.0);
            let nrm = d.perp();
            let step = pl.offset.dot(nrm);
            if step.abs() <= 1e-12 {
                continue;
            }
            let (mut kmin, mut kmax) = (f64::INFINITY, f64::NEG_INFINITY);
            for c in &corners {
                let k = c.sub(pl.base).dot(nrm) / step;
                kmin = kmin.min(k);
                kmax = kmax.max(k);
            }
            let mut k = kmin.floor() as i64;
            while k <= kmax.ceil() as i64 {
                let q = pl.base.add(pl.offset.mul(k as f64));
                let mut ts: Vec<f64> = vec![];
                for (a, b) in &edges {
                    let ex = b.x - a.x;
                    let ey = b.y - a.y;
                    let denom = d.x * ey - d.y * ex;
                    if denom.abs() < 1e-14 {
                        continue;
                    }
                    let wx = a.x - q.x;
                    let wy = a.y - q.y;
                    let t = (wx * ey - wy * ex) / denom;
                    let u = (wx * d.y - wy * d.x) / denom;
                    if (0.0..1.0).contains(&u) {
                        ts.push(t);
                    }
                }
                if ts.len() >= 2 {
                    ts.sort_by(|a, b| a.partial_cmp(b).unwrap());
                    let mut i = 0;
                    while i + 1 < ts.len() {
                        if pl.dashes.is_empty() {
                            segs.push((q.add(d.mul(ts[i])), q.add(d.mul(ts[i + 1]))));
                        } else {
                            dash_span(q, d, ts[i], ts[i + 1], &pl.dashes, &mut segs);
                        }
                        i += 2;
                    }
                }
                if segs.len() > 200_000 {
                    break 'outer;
                }
                k += 1;
            }
        }
        let buf = self.lines.entry((key, color)).or_default();
        for (a, b) in &segs {
            let (p, q) = (m.apply(*a), m.apply(*b));
            buf.extend_from_slice(&[p.x, p.y, q.x, q.y]);
            self.ext.add(p.x, p.y);
            self.ext.add(q.x, q.y);
        }
        self.segment_total += segs.len();
    }

    fn finish_xlines(&mut self) {
        if self.xlines.is_empty() {
            return;
        }
        let ext = if self.ext.is_empty() { BBox::new(0.0, 0.0, 100.0, 100.0) } else { self.ext };
        let big = ext.diagonal().max(1.0) * 10.0;
        let c = ext.center();
        let xl = std::mem::take(&mut self.xlines);
        for x in xl {
            let dist = x.base.dist(c) + big;
            let p0 = if x.ray { x.base } else { x.base.sub(x.dir.mul(dist)) };
            let p1 = x.base.add(x.dir.mul(dist));
            self.lines.entry((x.key, x.color)).or_default().extend_from_slice(&[p0.x, p0.y, p1.x, p1.y]);
        }
    }

    /// Bu yapıcıdaki tüm geometriyi dünya segmentleri olarak verir (seçim için).
    pub fn all_segments(&self) -> Vec<(V2, V2)> {
        let mut out = vec![];
        for buf in self.lines.values() {
            for s in buf.chunks_exact(4) {
                out.push((V2::new(s[0], s[1]), V2::new(s[2], s[3])));
            }
        }
        for f in &self.fills {
            for r in &f.rings {
                let n = r.len() / 2;
                for i in 0..n {
                    let j = (i + 1) % n;
                    out.push((V2::new(r[i * 2], r[i * 2 + 1]), V2::new(r[j * 2], r[j * 2 + 1])));
                }
            }
        }
        for p in self.points.values() {
            for s in p.chunks_exact(2) {
                out.push((V2::new(s[0], s[1]), V2::new(s[0], s[1])));
            }
        }
        out
    }

    pub fn layer_names(&self) -> &[String] {
        &self.layer_names
    }
    pub fn keys(&self) -> &[Vec<usize>] {
        &self.keys
    }
}

pub fn spline_points(s: &SplineData, tol: f64) -> Vec<V2> {
    if s.ctrl.len() >= 2 {
        let c: Vec<V2> = s.ctrl.iter().map(|p| p.xy()).collect();
        nurbs_points(s.degree.max(1) as usize, &s.knots, &c, &s.weights, tol)
    } else {
        let f: Vec<V2> = s.fit.iter().map(|p| p.xy()).collect();
        fit_points_curve(&f, s.closed)
    }
}

pub fn polyline_points(p: &PolyData, tol: f64) -> Vec<V2> {
    let vs = &p.verts;
    if vs.is_empty() {
        return vec![];
    }
    let mut pts = vec![vs[0].p.xy()];
    let seg = if p.closed { vs.len() } else { vs.len() - 1 };
    for i in 0..seg {
        let a = vs[i];
        let b = vs[(i + 1) % vs.len()];
        bulge_arc(a.p.xy(), b.p.xy(), if p.is3d { 0.0 } else { a.bulge }, tol, &mut pts);
    }
    pts
}

/// Kesikli çizgi; çok fazla parça olacaksa None (düz çizilir).
fn dash(w: &[f64], pat: &[f64], buf: &mut Vec<f64>) -> Option<usize> {
    let total: f64 = pat.iter().map(|p| p.abs()).sum();
    if total <= 0.0 {
        return None;
    }
    let count = w.len() / 2;
    let mut len = 0.0;
    for i in 0..count - 1 {
        len += ((w[i * 2 + 2] - w[i * 2]).powi(2) + (w[i * 2 + 3] - w[i * 2 + 1]).powi(2)).sqrt();
    }
    if len / total > 2000.0 || len < total * 0.5 {
        return None;
    }
    let mut pi = 0usize;
    let mut remain = pat[0].abs();
    let mut on = pat[0] >= 0.0;
    let dot = total * 0.002;
    let mut n = 0;
    for i in 0..count - 1 {
        let (mut x0, mut y0) = (w[i * 2], w[i * 2 + 1]);
        let (x1, y1) = (w[i * 2 + 2], w[i * 2 + 3]);
        let mut seg = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
        if seg == 0.0 {
            continue;
        }
        let (ux, uy) = ((x1 - x0) / seg, (y1 - y0) / seg);
        let mut guard = 0;
        while seg > 0.0 && guard < 100_000 {
            guard += 1;
            let step = seg.min(remain);
            let (nx, ny) = (x0 + ux * step, y0 + uy * step);
            if on {
                if pat[pi] == 0.0 {
                    buf.extend_from_slice(&[x0, y0, x0 + ux * dot, y0 + uy * dot]);
                } else {
                    buf.extend_from_slice(&[x0, y0, nx, ny]);
                }
                n += 1;
            }
            x0 = nx;
            y0 = ny;
            seg -= step;
            remain -= step;
            if remain <= 1e-12 {
                pi = (pi + 1) % pat.len();
                remain = pat[pi].abs();
                on = pat[pi] >= 0.0;
                if pat[pi] == 0.0 {
                    buf.extend_from_slice(&[x0, y0, x0 + ux * dot, y0 + uy * dot]);
                    n += 1;
                    pi = (pi + 1) % pat.len();
                    remain = pat[pi].abs();
                    on = pat[pi] >= 0.0;
                }
            }
        }
    }
    Some(n)
}

fn dash_span(q: V2, d: V2, t0: f64, t1: f64, dashes: &[f64], out: &mut Vec<(V2, V2)>) {
    let total: f64 = dashes.iter().map(|x| x.abs()).sum();
    if total <= 0.0 || (t1 - t0) / total > 500.0 {
        out.push((q.add(d.mul(t0)), q.add(d.mul(t1))));
        return;
    }
    let start = t0 - t0.rem_euclid(total);
    let mut t = start;
    let mut i = 0;
    let dot = total * 0.01;
    let mut guard = 0;
    while t < t1 && guard < 100_000 {
        guard += 1;
        let len = dashes[i].abs();
        let a = t.max(t0);
        let b = (t + if dashes[i] == 0.0 { dot } else { len }).min(t1);
        if dashes[i] >= 0.0 && b > a {
            out.push((q.add(d.mul(a)), q.add(d.mul(b))));
        }
        t += len;
        i = (i + 1) % dashes.len();
        if len == 0.0 && dashes.iter().all(|x| *x == 0.0) {
            break;
        }
    }
}

pub fn estimate_extents(doc: &Document) -> BBox {
    let mut b = BBox::EMPTY;
    if let (Some(a), Some(c)) = (doc.ext_min, doc.ext_max) {
        let w = c.x - a.x;
        if w > 0.0 && w < 1e12 {
            b.add(a.x, a.y);
            b.add(c.x, c.y);
            return b;
        }
    }
    for e in doc.entities.iter().take(200_000) {
        match &e.g {
            Geom::Line { a, b: c } => {
                b.add(a.x, a.y);
                b.add(c.x, c.y);
            }
            Geom::Circle { c, r } | Geom::Arc { c, r, .. } => {
                b.add(c.x - r, c.y - r);
                b.add(c.x + r, c.y + r);
            }
            Geom::Polyline(p) => {
                for v in &p.verts {
                    b.add(v.p.x, v.p.y);
                }
            }
            Geom::Insert(i) => b.add(i.insert.x, i.insert.y),
            Geom::Text(t) => b.add(t.insert.x, t.insert.y),
            _ => {}
        }
    }
    b
}

// ===================================================== ikili kodlama

struct W(Vec<u8>);
impl W {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn f64(&mut self, v: f64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn str(&mut self, s: &str) {
        self.u32(s.len() as u32);
        self.0.extend_from_slice(s.as_bytes());
    }
    fn pad4(&mut self) {
        while self.0.len() % 4 != 0 {
            self.0.push(0);
        }
    }
    fn bbox(&mut self, b: &BBox) {
        self.f64(b.min_x);
        self.f64(b.min_y);
        self.f64(b.max_x);
        self.f64(b.max_y);
    }
}

/// Sahneyi Flutter tarafının okuyacağı ikili biçime kodlar.
///
/// Biçim (little-endian): "CGS1", kapsam, katmanlar, anahtarlar,
/// çizgi partileri, nokta partileri, dolgular, metinler. Float dizileri 4 bayta hizalıdır.
pub fn encode_scene(b: &SceneBuilder, doc: &Document) -> Vec<u8> {
    let mut w = W(Vec::with_capacity(1 << 20));
    w.0.extend_from_slice(b"CGS1");
    let ext = if b.ext.is_empty() { BBox::new(0.0, 0.0, 100.0, 100.0) } else { b.ext };
    w.bbox(&ext);
    w.u32(b.segment_total as u32);
    // katmanlar
    w.u32(b.layer_names.len() as u32);
    for name in &b.layer_names {
        let l = doc.layers.get(name);
        w.str(name);
        w.u32(l.map(|l| l.argb()).unwrap_or(FOREGROUND));
        w.u8(l.map(|l| l.on as u8).unwrap_or(1));
        w.u8(l.map(|l| l.frozen as u8).unwrap_or(0));
        w.u8(l.map(|l| l.locked as u8).unwrap_or(0));
        w.u8(0);
    }
    w.u32(b.keys.len() as u32);
    for k in &b.keys {
        w.u32(k.len() as u32);
        for li in k {
            w.u32(*li as u32);
        }
    }
    // döşeme ızgarası
    const GRID: i64 = 24;
    let tw = ext.width().max(1e-9) / GRID as f64;
    let th = ext.height().max(1e-9) / GRID as f64;
    let tile = |x: f64, y: f64| -> i64 {
        let tx = (((x - ext.min_x) / tw).floor() as i64).clamp(0, GRID - 1);
        let ty = (((y - ext.min_y) / th).floor() as i64).clamp(0, GRID - 1);
        ty * GRID + tx
    };
    // çizgiler
    let mut batches: Vec<(u32, usize, BBox, Vec<f64>)> = vec![];
    let mut keys_sorted: Vec<_> = b.lines.keys().copied().collect();
    keys_sorted.sort();
    for k in keys_sorted {
        let buf = &b.lines[&k];
        let mut tiles: HashMap<i64, Vec<usize>> = HashMap::new();
        for (s, seg) in buf.chunks_exact(4).enumerate() {
            tiles.entry(tile(seg[0], seg[1])).or_default().push(s);
        }
        let mut tk: Vec<_> = tiles.keys().copied().collect();
        tk.sort();
        for t in tk {
            let idxs = &tiles[&t];
            let mut bb = BBox::EMPTY;
            let mut data = Vec::with_capacity(idxs.len() * 4);
            for &s in idxs {
                let seg = &buf[s * 4..s * 4 + 4];
                bb.add(seg[0], seg[1]);
                bb.add(seg[2], seg[3]);
                data.extend_from_slice(seg);
            }
            if !bb.is_empty() {
                batches.push((k.1, k.0, bb, data));
            }
        }
    }
    w.u32(batches.len() as u32);
    for (color, key, bb, data) in &batches {
        let c = bb.center();
        w.u32(*color);
        w.u32(*key as u32);
        w.f64(c.x);
        w.f64(c.y);
        w.bbox(bb);
        w.u32(data.len() as u32);
        w.pad4();
        for v in data.chunks_exact(2) {
            w.f32((v[0] - c.x) as f32);
            w.f32((v[1] - c.y) as f32);
        }
    }
    // noktalar
    let mut pkeys: Vec<_> = b.points.keys().copied().collect();
    pkeys.sort();
    w.u32(pkeys.len() as u32);
    for k in pkeys {
        let buf = &b.points[&k];
        let mut bb = BBox::EMPTY;
        for p in buf.chunks_exact(2) {
            bb.add(p[0], p[1]);
        }
        let c = if bb.is_empty() { V2::ZERO } else { bb.center() };
        w.u32(k.1);
        w.u32(k.0 as u32);
        w.f64(c.x);
        w.f64(c.y);
        w.bbox(&bb);
        w.u32(buf.len() as u32);
        w.pad4();
        for p in buf.chunks_exact(2) {
            w.f32((p[0] - c.x) as f32);
            w.f32((p[1] - c.y) as f32);
        }
    }
    // dolgular
    w.u32(b.fills.len() as u32);
    for f in &b.fills {
        let mut bb = BBox::EMPTY;
        for r in &f.rings {
            for p in r.chunks_exact(2) {
                bb.add(p[0], p[1]);
            }
        }
        let c = if bb.is_empty() { V2::ZERO } else { bb.center() };
        w.u32(f.color);
        w.u32(f.key as u32);
        w.f32(f.alpha);
        w.f64(c.x);
        w.f64(c.y);
        w.bbox(&bb);
        w.u32(f.rings.len() as u32);
        for r in &f.rings {
            w.u32(r.len() as u32);
            w.pad4();
            for p in r.chunks_exact(2) {
                w.f32((p[0] - c.x) as f32);
                w.f32((p[1] - c.y) as f32);
            }
        }
    }
    // metinler
    w.u32(b.texts.len() as u32);
    for t in &b.texts {
        w.str(&t.text);
        for v in [t.basis.a, t.basis.b, t.basis.c, t.basis.d, t.basis.e, t.basis.f] {
            w.f64(v);
        }
        w.f32(t.h_anchor);
        w.u8(t.v_mode);
        w.f32(t.wrap);
        w.f32(t.fit);
        w.f32(t.spacing);
        w.u32(t.color);
        w.u32(t.key as u32);
        w.bbox(&t.bbox);
        w.f64(t.world_h);
    }
    w.0
}

/// Tam sahneyi üretip kodlar.
pub fn build_scene(doc: &Document) -> Vec<u8> {
    let mut b = SceneBuilder::new(doc);
    b.build_all();
    encode_scene(&b, doc)
}

/// Yalnızca verilen nesneleri (vurgulama için) çizgi tamponu olarak üretir:
/// x1,y1,x2,y2... f64 dizisi.
pub fn entity_segments(doc: &Document, e: &Entity, tol: f64) -> Vec<(V2, V2)> {
    let mut b = SceneBuilder::new(doc).with_tolerance(tol);
    b.emit(e, SceneBuilder::root_ctx());
    b.finish_xlines();
    let mut segs = b.all_segments();
    for t in &b.texts {
        let bb = t.bbox;
        let c = [V2::new(bb.min_x, bb.min_y), V2::new(bb.max_x, bb.min_y), V2::new(bb.max_x, bb.max_y), V2::new(bb.min_x, bb.max_y)];
        for i in 0..4 {
            segs.push((c[i], c[(i + 1) % 4]));
        }
    }
    segs
}

#[cfg(test)]
mod sane_tests {
    use super::*;

    #[test]
    fn non_finite_geometry_is_dropped() {
        let mut d = Document::new_drawing();
        d.entities.push(Entity::new(Geom::Line { a: V3::new(0.0, 0.0, 0.0), b: V3::new(10.0, 0.0, 0.0) }));
        d.entities.push(Entity::new(Geom::Line { a: V3::new(f64::NAN, 0.0, 0.0), b: V3::new(1.0, 1.0, 0.0) }));
        d.entities.push(Entity::new(Geom::Line { a: V3::new(1e300, 0.0, 0.0), b: V3::new(1.0, 1.0, 0.0) }));
        d.entities.push(Entity::new(Geom::Circle { c: V3::new(f64::INFINITY, 0.0, 0.0), r: 1.0 }));
        d.assign_ids();
        let s = build_scene(&d);
        let f = |o: usize| f64::from_le_bytes(s[o..o + 8].try_into().unwrap());
        // kapsam yalnızca sağlam çizgiden gelir
        assert_eq!((f(4), f(12), f(20), f(28)), (0.0, 0.0, 10.0, 0.0));
        let segs = u32::from_le_bytes(s[36..40].try_into().unwrap());
        assert_eq!(segs, 1);
    }
}
