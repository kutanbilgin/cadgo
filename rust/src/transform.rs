//! Nesnelere benzerlik dönüşümü (taşı, döndür, ölçekle, aynala) uygulama.
//!
//! Tüm düzenleme komutları benzerlik dönüşümleridir (açıları korur). Ölçek
//! tek tiptir; aynalamada determinant negatiftir.

use crate::geom::*;
use crate::model::*;

#[derive(Debug)]
pub struct TransformError(pub String);

/// Varsayılan dışı ekstrüzyonu (0,0,-1) normal hâle getirir; başka eğik
/// ekstrüzyonlar için hata döner.
pub fn normalize_extrusion(e: &mut Entity) -> Result<(), TransformError> {
    if !e.uses_ocs() || e.c.extrusion.is_default_extrusion() {
        return Ok(());
    }
    let n = e.c.extrusion.norm();
    if n.x.abs() > 1e-9 || n.y.abs() > 1e-9 || n.z >= 0.0 {
        return Err(TransformError(format!("{} eğik bir düzlemde çizilmiş; bu nesne henüz düzenlenemiyor.", e.display_name())));
    }
    // (0,0,-1): OCS'de x ekseni ters. x -> -x aynalaması ile dünya koordinatına geç.
    let flip = M2::scale(-1.0, 1.0);
    apply_geom(e, &flip, true)?;
    e.c.extrusion = V3::Z;
    Ok(())
}

fn tp(m: &M2, p: V3) -> V3 {
    let q = m.apply(p.xy());
    V3::new(q.x, q.y, p.z)
}

fn tv(m: &M2, v: V3) -> V3 {
    let q = m.apply_vec(v.xy());
    V3::new(q.x, q.y, v.z)
}

/// Nesneye dönüşüm uygular (WCS'de).
pub fn transform_entity(e: &mut Entity, m: &M2) -> Result<(), TransformError> {
    normalize_extrusion(e)?;
    apply_geom(e, m, false)
}

fn apply_geom(e: &mut Entity, m: &M2, ocs_flip: bool) -> Result<(), TransformError> {
    let det = m.det();
    let refl = det < 0.0;
    let s = m.scale_factor();
    let ang = |a: f64| m.apply_angle(a);
    match &mut e.g {
        Geom::Line { a, b } => {
            if ocs_flip {
                return Ok(());
            }
            *a = tp(m, *a);
            *b = tp(m, *b);
        }
        Geom::Point { p } => *p = tp(m, *p),
        Geom::Circle { c, r } => {
            *c = tp(m, *c);
            *r *= s;
        }
        Geom::Arc { c, r, start, end } => {
            *c = tp(m, *c);
            *r *= s;
            let (s0, e0) = (ang(*start), ang(*end));
            if refl {
                *start = normalize_angle(e0);
                *end = normalize_angle(s0);
            } else {
                *start = normalize_angle(s0);
                *end = normalize_angle(e0);
            }
        }
        Geom::Ellipse { c, major, start, end, .. } => {
            if ocs_flip {
                return Ok(());
            }
            *c = tp(m, *c);
            *major = tv(m, *major);
            if refl {
                let (s0, e0) = (*start, *end);
                *start = normalize_angle(-e0);
                *end = normalize_angle(-s0);
                if (*end - *start).abs() < 1e-12 {
                    *end = *start + TWO_PI;
                }
            }
        }
        Geom::Polyline(p) => {
            if p.is3d && ocs_flip {
                return Ok(());
            }
            for v in p.verts.iter_mut() {
                v.p = tp(m, v.p);
                v.sw *= s;
                v.ew *= s;
                if refl && !p.is3d {
                    v.bulge = -v.bulge;
                }
            }
            p.const_width *= s;
        }
        Geom::Spline(sp) => {
            if ocs_flip {
                return Ok(());
            }
            for c in sp.ctrl.iter_mut() {
                *c = tp(m, *c);
            }
            for c in sp.fit.iter_mut() {
                *c = tp(m, *c);
            }
        }
        Geom::Solid { pts, filled, .. } => {
            if !*filled && ocs_flip {
                return Ok(());
            }
            for p in pts.iter_mut() {
                *p = tp(m, *p);
            }
        }
        Geom::Text(t) => {
            if ocs_flip {
                // OCS (0,0,-1) metni: birebir aynı görünüm için ayna bayrağı
                t.insert = tp(m, t.insert);
                if let Some(a) = t.align_pt.as_mut() {
                    *a = tp(m, *a);
                }
                t.rotation = normalize_angle(-t.rotation);
                t.mirror_x = !t.mirror_x;
            } else {
                transform_text(t, m, refl, s)
            }
        }
        Geom::MText(t) => {
            if ocs_flip {
                return Ok(());
            }
            t.insert = tp(m, t.insert);
            t.height *= s;
            t.width *= s;
            let mut r = ang(t.rotation);
            if refl {
                r += std::f64::consts::PI;
                // okunabilirlik: hizalamayı yatayda ters çevir
                let col = (t.attachment - 1) % 3;
                let row = (t.attachment - 1) / 3;
                t.attachment = row * 3 + (2 - col) + 1;
            }
            t.rotation = normalize_angle(r);
        }
        Geom::Insert(ins) => {
            let l = m.mul(&M2::rotate(ins.rotation)).mul(&M2::scale(ins.sx, ins.sy));
            let lin = M2 { e: 0.0, f: 0.0, ..l };
            let u = lin.apply_vec(V2::new(1.0, 0.0));
            let v = lin.apply_vec(V2::new(0.0, 1.0));
            let (theta, sx) = if lin.det() >= 0.0 { (u.angle(), u.len()) } else { (u.mul(-1.0).angle(), -u.len()) };
            let sy = v.dot(V2::new(-theta.sin(), theta.cos()));
            // Orijinal işaretleri koru: negatif sx/sy için dönüştürme yukarıda ele alınır
            ins.insert = tp(m, ins.insert);
            ins.rotation = normalize_angle(theta);
            ins.sx = sx;
            ins.sy = sy;
            ins.sz *= s;
            ins.col_spacing *= s;
            ins.row_spacing *= s;
            for a in ins.attribs.iter_mut() {
                if let Geom::Text(t) = &mut a.g {
                    transform_text(t, m, refl, s);
                }
            }
        }
        Geom::Dimension(d) => {
            if ocs_flip {
                return Ok(());
            }
            for p in [&mut d.def_pt, &mut d.text_mid, &mut d.p13, &mut d.p14, &mut d.p15, &mut d.p16] {
                *p = tp(m, *p);
            }
            d.rotation = ang(d.rotation);
        }
        Geom::Leader { verts, .. } => {
            for v in verts.iter_mut() {
                *v = tp(m, *v);
            }
        }
        Geom::XLine { base, dir, .. } => {
            *base = tp(m, *base);
            *dir = tv(m, *dir).norm();
        }
        Geom::Hatch(h) => {
            for l in h.loops.iter_mut() {
                for p in l.pts.iter_mut() {
                    *p = m.apply(*p);
                }
            }
            for pl in h.lines.iter_mut() {
                pl.base = m.apply(pl.base);
                pl.offset = m.apply_vec(pl.offset);
                pl.angle = ang(pl.angle);
                for d in pl.dashes.iter_mut() {
                    *d *= s;
                }
            }
            h.scale *= s;
            h.angle = ang(h.angle);
        }
        Geom::Image { boundary, .. } => {
            for p in boundary.iter_mut() {
                *p = tp(m, *p);
            }
        }
        Geom::Unsupported { name } => {
            return Err(TransformError(format!("{} türü nesneler düzenlenemiyor.", name)));
        }
    }
    Ok(())
}

fn transform_text(t: &mut TextData, m: &M2, refl: bool, s: f64) {
    t.insert = tp(m, t.insert);
    if let Some(a) = t.align_pt.as_mut() {
        *a = tp(m, *a);
    }
    t.height *= s;
    let mut r = m.apply_angle(t.rotation);
    if refl {
        // MIRRTEXT=0 davranışı: metin okunur kalır.
        r += std::f64::consts::PI;
        match t.halign {
            HAlign::Left => {
                if t.align_pt.is_none() {
                    t.align_pt = Some(t.insert);
                }
                t.halign = HAlign::Right;
            }
            HAlign::Right => t.halign = HAlign::Left,
            _ => {}
        }
        if t.halign == HAlign::Left && t.valign == VAlign::Baseline {
            if let Some(a) = t.align_pt {
                t.insert = a;
            }
        }
    }
    t.rotation = normalize_angle(r);
}

/// Dimension nesnesinin bloğu da taşınmalıdır; çağıran taraf bloğu ayrıca dönüştürür.
pub fn transform_block_entities(list: &mut [Entity], m: &M2) -> Result<(), TransformError> {
    for e in list.iter_mut() {
        transform_entity(e, m)?;
    }
    Ok(())
}
