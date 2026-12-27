//! Seçili nesnenin özelliklerini okuma ve düzenleme (JSON).

use crate::colors::*;
use crate::curves::*;
use crate::geom::*;
use crate::model::*;
use crate::scene::{polyline_points, spline_points};
use crate::text::{mtext_to_plain, plain_to_mtext};
use serde_json::{json, Value};

fn field(key: &str, label: &str, value: Value, kind: &str, editable: bool) -> Value {
    json!({"key": key, "label": label, "value": value, "kind": kind, "editable": editable})
}

fn num(key: &str, label: &str, v: f64, editable: bool) -> Value {
    field(key, label, json!(v), "number", editable)
}

fn ang(key: &str, label: &str, v: f64, editable: bool) -> Value {
    field(key, label, json!(deg(normalize_angle(v))), "angle", editable)
}

fn polyline_length(p: &PolyData) -> f64 {
    polyline_points(p, 0.0).windows(2).map(|s| s[0].dist(s[1])).sum()
}

/// Nesnenin özellik listesi
pub fn get_props(doc: &Document, e: &Entity) -> Value {
    let mut f: Vec<Value> = vec![];
    let color_label = match (e.c.true_color, e.c.aci) {
        (Some(tc), _) => format!("#{:06X}", tc & 0xFF_FFFF),
        (None, BY_LAYER) => "Katmana göre".into(),
        (None, BY_BLOCK) => "Bloğa göre".into(),
        (None, a) => format!("{}", a),
    };
    match &e.g {
        Geom::Line { a, b } => {
            f.push(num("start_x", "Başlangıç X", a.x, true));
            f.push(num("start_y", "Başlangıç Y", a.y, true));
            f.push(num("end_x", "Bitiş X", b.x, true));
            f.push(num("end_y", "Bitiş Y", b.y, true));
            f.push(num("length", "Uzunluk", a.xy().dist(b.xy()), true));
            f.push(ang("angle", "Açı", b.xy().sub(a.xy()).angle(), true));
            f.push(num("dx", "ΔX", b.x - a.x, false));
            f.push(num("dy", "ΔY", b.y - a.y, false));
        }
        Geom::Circle { c, r } => {
            f.push(num("center_x", "Merkez X", c.x, true));
            f.push(num("center_y", "Merkez Y", c.y, true));
            f.push(num("radius", "Yarıçap", *r, true));
            f.push(num("diameter", "Çap", r * 2.0, true));
            f.push(num("circumference", "Çevre", TWO_PI * r, false));
            f.push(num("area", "Alan", std::f64::consts::PI * r * r, false));
        }
        Geom::Arc { c, r, start, end } => {
            let sweep = normalize_angle(end - start);
            f.push(num("center_x", "Merkez X", c.x, true));
            f.push(num("center_y", "Merkez Y", c.y, true));
            f.push(num("radius", "Yarıçap", *r, true));
            f.push(ang("start_angle", "Başlangıç açısı", *start, true));
            f.push(ang("end_angle", "Bitiş açısı", *end, true));
            f.push(num("arc_length", "Yay uzunluğu", r * sweep, false));
            f.push(field("sweep", "Kapsanan açı", json!(deg(sweep)), "angle", false));
        }
        Geom::Ellipse { c, major, ratio, .. } => {
            f.push(num("center_x", "Merkez X", c.x, true));
            f.push(num("center_y", "Merkez Y", c.y, true));
            f.push(num("major_radius", "Büyük yarıçap", major.len(), true));
            f.push(num("minor_radius", "Küçük yarıçap", major.len() * ratio, false));
            f.push(num("ratio", "Oran", *ratio, true));
        }
        Geom::Polyline(p) => {
            f.push(field("vertex_count", "Köşe sayısı", json!(p.verts.len()), "int", false));
            if p.mesh_m == 0 && p.faces.is_empty() {
                f.push(field("closed", "Kapalı", json!(p.closed), "bool", true));
                f.push(num("length", "Uzunluk", polyline_length(p), false));
                if p.closed {
                    let pts = polyline_points(p, 0.0);
                    f.push(num("area", "Alan", polygon_area(&pts).abs(), false));
                }
                if !p.is3d {
                    f.push(num("const_width", "Genel genişlik", p.const_width, true));
                    f.push(num("elevation", "Yükseklik (Z)", p.elevation, true));
                }
            }
        }
        Geom::Spline(s) => {
            f.push(field("degree", "Derece", json!(s.degree), "int", false));
            f.push(field("ctrl_count", "Kontrol noktası", json!(s.ctrl.len()), "int", false));
            let pts = spline_points(s, 0.0);
            f.push(num("length", "Uzunluk (yaklaşık)", pts.windows(2).map(|w| w[0].dist(w[1])).sum(), false));
        }
        Geom::Point { p } => {
            f.push(num("x", "X", p.x, true));
            f.push(num("y", "Y", p.y, true));
            f.push(num("z", "Z", p.z, true));
        }
        Geom::Text(t) => {
            f.push(field("text", "Metin", json!(t.text), "text", true));
            f.push(num("x", "Konum X", t.insert.x, true));
            f.push(num("y", "Konum Y", t.insert.y, true));
            f.push(num("height", "Yükseklik", t.height, true));
            f.push(ang("rotation", "Döndürme", t.rotation, true));
            f.push(num("width_factor", "Genişlik çarpanı", t.width_factor, true));
            f.push(field("style", "Yazı stili", json!(t.style), "string", false));
            if let Some(tag) = &t.tag {
                f.push(field("tag", "Etiket", json!(tag), "string", false));
            }
        }
        Geom::MText(t) => {
            f.push(field("text", "Metin", json!(mtext_to_plain(&t.text)), "multiline", true));
            f.push(num("x", "Konum X", t.insert.x, true));
            f.push(num("y", "Konum Y", t.insert.y, true));
            f.push(num("height", "Yükseklik", t.height, true));
            f.push(num("width", "Kutu genişliği", t.width, true));
            f.push(ang("rotation", "Döndürme", t.rotation, true));
        }
        Geom::Insert(i) => {
            f.push(field("block", "Blok adı", json!(i.block), "string", false));
            f.push(num("x", "Konum X", i.insert.x, true));
            f.push(num("y", "Konum Y", i.insert.y, true));
            f.push(num("scale_x", "Ölçek X", i.sx, true));
            f.push(num("scale_y", "Ölçek Y", i.sy, true));
            f.push(ang("rotation", "Döndürme", i.rotation, true));
            if i.cols > 1 || i.rows > 1 {
                f.push(field("array", "Dizi", json!(format!("{} × {}", i.cols, i.rows)), "string", false));
            }
            let count = doc.blocks.get(&i.block).map(|b| b.entities.len()).unwrap_or(0);
            f.push(field("block_entities", "Bloktaki nesne", json!(count), "int", false));
            for a in &i.attribs {
                if let Geom::Text(t) = &a.g {
                    f.push(field(&format!("attr:{}", t.tag.clone().unwrap_or_default()), &format!("Öznitelik: {}", t.tag.clone().unwrap_or_default()), json!(t.text), "text", true));
                }
            }
        }
        Geom::Dimension(d) => {
            f.push(num("measurement", "Ölçülen değer", if d.measurement != 0.0 { d.measurement } else { d.p13.xy().dist(d.p14.xy()) }, false));
            let kind = match d.dim_type & 7 {
                0 => "Doğrusal",
                1 => "Hizalı",
                2 => "Açısal",
                3 => "Çap",
                4 => "Yarıçap",
                5 => "Açısal (3 nokta)",
                _ => "Koordinat",
            };
            f.push(field("dim_kind", "Ölçü türü", json!(kind), "string", false));
            f.push(field("text_override", "Metin geçersiz kılma", json!(d.text), "string", false));
        }
        Geom::Hatch(h) => {
            f.push(field("pattern", "Desen", json!(if h.solid { "SOLID".to_string() } else { h.pattern.clone() }), "string", false));
            f.push(field("loops", "Sınır sayısı", json!(h.loops.len()), "int", false));
            let mut area = 0.0;
            for l in &h.loops {
                let a = polygon_area(&l.pts);
                area += if l.flags & 1 != 0 || h.loops.len() == 1 { a.abs() } else { -a.abs() };
            }
            f.push(num("area", "Alan (yaklaşık)", area.abs(), false));
        }
        Geom::Leader { verts, .. } => {
            f.push(field("vertex_count", "Köşe sayısı", json!(verts.len()), "int", false));
        }
        Geom::Solid { pts, .. } => {
            let p: Vec<V2> = vec![pts[0].xy(), pts[1].xy(), pts[3].xy(), pts[2].xy()];
            f.push(num("area", "Alan", polygon_area(&p).abs(), false));
        }
        Geom::XLine { base, dir, .. } => {
            f.push(num("x", "Taban X", base.x, false));
            f.push(num("y", "Taban Y", base.y, false));
            f.push(ang("angle", "Açı", dir.xy().angle(), false));
        }
        Geom::Image { .. } | Geom::Unsupported { .. } => {}
    }
    if e.c.thickness != 0.0 {
        f.push(num("thickness", "Kalınlık (3B)", e.c.thickness, true));
    }
    json!({
        "id": e.c.id,
        "type": e.type_name(),
        "name": e.display_name(),
        "layer": e.c.layer,
        "color": color_label,
        "aci": e.c.aci,
        "linetype": e.c.linetype,
        "fields": f,
    })
}

#[derive(Debug)]
pub struct PropError(pub String);

/// Bir özelliği değiştirilmiş yeni nesne döndürür (komut motoru uygular).
pub fn set_prop(e: &Entity, key: &str, value: &Value) -> Result<Entity, PropError> {
    let mut n = e.clone();
    let fnum = || -> Result<f64, PropError> {
        let v = value.as_f64().or_else(|| value.as_str().and_then(|s| s.replace(',', ".").trim().parse().ok())).ok_or_else(|| PropError("Geçerli bir sayı girin.".into()))?;
        if !v.is_finite() {
            return Err(PropError("Geçerli bir sayı girin.".into()));
        }
        Ok(v)
    };
    let positive = |v: f64, what: &str| -> Result<f64, PropError> {
        if v <= 0.0 {
            Err(PropError(format!("{} sıfırdan büyük olmalı.", what)))
        } else {
            Ok(v)
        }
    };
    let fstr = || -> String { value.as_str().map(|s| s.to_string()).unwrap_or_else(|| value.to_string()) };

    match key {
        "layer" => {
            let s = fstr();
            if s.trim().is_empty() {
                return Err(PropError("Katman adı boş olamaz.".into()));
            }
            n.c.layer = s.trim().to_string();
            return Ok(n);
        }
        "aci" => {
            let v = fnum()? as i32;
            if !(0..=256).contains(&v) {
                return Err(PropError("Renk 0-256 arasında olmalı (256 = katmana göre).".into()));
            }
            n.c.aci = v;
            n.c.true_color = None;
            return Ok(n);
        }
        "linetype" => {
            n.c.linetype = fstr();
            return Ok(n);
        }
        "thickness" => {
            n.c.thickness = fnum()?;
            return Ok(n);
        }
        _ => {}
    }

    let unknown = || PropError(format!("'{}' özelliği bu nesnede değiştirilemez.", key));
    match &mut n.g {
        Geom::Line { a, b } => match key {
            "start_x" => a.x = fnum()?,
            "start_y" => a.y = fnum()?,
            "end_x" => b.x = fnum()?,
            "end_y" => b.y = fnum()?,
            "length" => {
                let l = positive(fnum()?, "Uzunluk")?;
                let d = b.xy().sub(a.xy()).norm();
                let d = if d.len() == 0.0 { V2::new(1.0, 0.0) } else { d };
                let q = a.xy().add(d.mul(l));
                b.x = q.x;
                b.y = q.y;
            }
            "angle" => {
                let l = a.xy().dist(b.xy());
                let q = a.xy().add(V2::polar(rad(fnum()?), l));
                b.x = q.x;
                b.y = q.y;
            }
            _ => return Err(unknown()),
        },
        Geom::Circle { c, r } => match key {
            "center_x" => c.x = fnum()?,
            "center_y" => c.y = fnum()?,
            "radius" => *r = positive(fnum()?, "Yarıçap")?,
            "diameter" => *r = positive(fnum()?, "Çap")? / 2.0,
            _ => return Err(unknown()),
        },
        Geom::Arc { c, r, start, end } => match key {
            "center_x" => c.x = fnum()?,
            "center_y" => c.y = fnum()?,
            "radius" => *r = positive(fnum()?, "Yarıçap")?,
            "start_angle" => *start = normalize_angle(rad(fnum()?)),
            "end_angle" => *end = normalize_angle(rad(fnum()?)),
            _ => return Err(unknown()),
        },
        Geom::Ellipse { c, major, ratio, .. } => match key {
            "center_x" => c.x = fnum()?,
            "center_y" => c.y = fnum()?,
            "major_radius" => {
                let l = positive(fnum()?, "Yarıçap")?;
                *major = major.norm().mul(l);
            }
            "ratio" => {
                let v = fnum()?;
                if !(v > 0.0 && v <= 1.0) {
                    return Err(PropError("Oran 0 ile 1 arasında olmalı.".into()));
                }
                *ratio = v;
            }
            _ => return Err(unknown()),
        },
        Geom::Polyline(p) => match key {
            "closed" => p.closed = value.as_bool().unwrap_or(false),
            "const_width" => {
                let v = fnum()?;
                if v < 0.0 {
                    return Err(PropError("Genişlik negatif olamaz.".into()));
                }
                p.const_width = v;
            }
            "elevation" => {
                let z = fnum()?;
                p.elevation = z;
                for v in p.verts.iter_mut() {
                    v.p.z = z;
                }
            }
            _ => return Err(unknown()),
        },
        Geom::Point { p } => match key {
            "x" => p.x = fnum()?,
            "y" => p.y = fnum()?,
            "z" => p.z = fnum()?,
            _ => return Err(unknown()),
        },
        Geom::Text(t) => match key {
            "text" => {
                let s = fstr();
                if s.trim().is_empty() {
                    return Err(PropError("Metin boş olamaz.".into()));
                }
                t.text = s;
            }
            "x" | "y" => {
                let v = fnum()?;
                let (dx, dy) = if key == "x" { (v - t.insert.x, 0.0) } else { (0.0, v - t.insert.y) };
                t.insert.x += dx;
                t.insert.y += dy;
                if let Some(a) = t.align_pt.as_mut() {
                    a.x += dx;
                    a.y += dy;
                }
            }
            "height" => t.height = positive(fnum()?, "Yükseklik")?,
            "rotation" => t.rotation = normalize_angle(rad(fnum()?)),
            "width_factor" => t.width_factor = positive(fnum()?, "Genişlik çarpanı")?,
            _ => return Err(unknown()),
        },
        Geom::MText(t) => match key {
            "text" => {
                let s = fstr();
                if s.trim().is_empty() {
                    return Err(PropError("Metin boş olamaz.".into()));
                }
                t.text = plain_to_mtext(&s);
            }
            "x" => t.insert.x = fnum()?,
            "y" => t.insert.y = fnum()?,
            "height" => t.height = positive(fnum()?, "Yükseklik")?,
            "width" => {
                let v = fnum()?;
                if v < 0.0 {
                    return Err(PropError("Genişlik negatif olamaz.".into()));
                }
                t.width = v;
            }
            "rotation" => t.rotation = normalize_angle(rad(fnum()?)),
            _ => return Err(unknown()),
        },
        Geom::Insert(i) => {
            if let Some(tag) = key.strip_prefix("attr:") {
                let s = fstr();
                let mut found = false;
                for a in i.attribs.iter_mut() {
                    if let Geom::Text(t) = &mut a.g {
                        if t.tag.as_deref() == Some(tag) {
                            t.text = s.clone();
                            found = true;
                        }
                    }
                }
                if !found {
                    return Err(unknown());
                }
            } else {
                match key {
                    "x" => {
                        let v = fnum()?;
                        let dx = v - i.insert.x;
                        i.insert.x = v;
                        move_attribs(&mut i.attribs, dx, 0.0);
                    }
                    "y" => {
                        let v = fnum()?;
                        let dy = v - i.insert.y;
                        i.insert.y = v;
                        move_attribs(&mut i.attribs, 0.0, dy);
                    }
                    "scale_x" => {
                        let v = fnum()?;
                        if v == 0.0 {
                            return Err(PropError("Ölçek sıfır olamaz.".into()));
                        }
                        i.sx = v;
                    }
                    "scale_y" => {
                        let v = fnum()?;
                        if v == 0.0 {
                            return Err(PropError("Ölçek sıfır olamaz.".into()));
                        }
                        i.sy = v;
                    }
                    "rotation" => i.rotation = normalize_angle(rad(fnum()?)),
                    _ => return Err(unknown()),
                }
            }
        }
        _ => return Err(unknown()),
    }
    Ok(n)
}

fn move_attribs(list: &mut [Entity], dx: f64, dy: f64) {
    for a in list {
        if let Geom::Text(t) = &mut a.g {
            t.insert.x += dx;
            t.insert.y += dy;
            if let Some(p) = t.align_pt.as_mut() {
                p.x += dx;
                p.y += dy;
            }
        }
    }
}

/// Ölçüm yardımcıları: noktalar arası uzunluk/alan
pub fn measure(points: &[V2]) -> Value {
    let total: f64 = points.windows(2).map(|w| w[0].dist(w[1])).sum();
    let area = if points.len() >= 3 { polygon_area(points).abs() } else { 0.0 };
    let last = if points.len() >= 2 {
        let d = points[points.len() - 1].sub(points[points.len() - 2]);
        json!({"length": d.len(), "angle": deg(normalize_angle(d.angle())), "dx": d.x, "dy": d.y})
    } else {
        Value::Null
    };
    json!({"total": total, "area": area, "last": last, "count": points.len()})
}

/// Kullanılmayan içe aktarma uyarılarını önlemek için yardımcı
pub fn arc_len(r: f64, s: f64, e: f64) -> f64 {
    let _ = arc_segment_count(r, e - s, 0.0);
    r * normalize_angle(e - s)
}
