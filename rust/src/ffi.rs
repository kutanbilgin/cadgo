//! Flutter'a C arayüzü.
//!
//! Bellek kuralları: `cg_*` fonksiyonlarının döndürdüğü metinler
//! `cg_string_free`, bayt dizileri `cg_bytes_free` ile serbest bırakılır.
//! Tüm çağrılar panik yakalar; panik hata JSON'una çevrilir.

use crate::i18n::localize;
use crate::dxf_read::read_dxf;
use crate::dxf_write::write_dxf;
use crate::edit::*;
use crate::geom::*;
use crate::model::*;
use crate::props;
use crate::scene;
use crate::view3d;
use serde_json::{json, Value};
use std::ffi::{c_char, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};

fn to_c(s: String) -> *mut c_char {
    CString::new(s.replace('\0', " ")).map(|c| c.into_raw()).unwrap_or(std::ptr::null_mut())
}

fn bytes_out(mut v: Vec<u8>, out_len: *mut usize) -> *mut u8 {
    v.shrink_to_fit();
    let len = v.len();
    let ptr = v.as_mut_ptr();
    std::mem::forget(v);
    if !out_len.is_null() {
        unsafe { *out_len = len };
    }
    ptr
}

#[no_mangle]
pub extern "C" fn cg_string_free(s: *mut c_char) {
    if !s.is_null() {
        unsafe {
            drop(CString::from_raw(s));
        }
    }
}

#[no_mangle]
pub extern "C" fn cg_bytes_free(p: *mut u8, len: usize) {
    if !p.is_null() {
        unsafe {
            drop(Vec::from_raw_parts(p, len, len));
        }
    }
}

#[no_mangle]
pub extern "C" fn cg_version() -> *mut c_char {
    to_c(env!("CARGO_PKG_VERSION").to_string())
}

/// Motor mesajlarının dili: "tr", "en", "de", "ru", "es".
#[no_mangle]
pub extern "C" fn cg_set_lang(code: *const c_char) {
    if code.is_null() {
        return;
    }
    let c = unsafe { std::ffi::CStr::from_ptr(code) }.to_string_lossy().into_owned();
    crate::i18n::set_lang(&c);
}

/// Özellik listesindeki görünen metinleri çevirir (kullanıcı verisine dokunmaz).
fn localize_props(mut v: Value) -> Value {
    for k in ["name", "color"] {
        if let Some(s) = v.get(k).and_then(|x| x.as_str()).map(localize) {
            v[k] = json!(s);
        }
    }
    if let Some(fields) = v.get_mut("fields").and_then(|f| f.as_array_mut()) {
        for f in fields {
            if let Some(s) = f.get("label").and_then(|x| x.as_str()).map(localize) {
                f["label"] = json!(s);
            }
            if f.get("key").and_then(|k| k.as_str()) == Some("dim_kind") {
                if let Some(s) = f.get("value").and_then(|x| x.as_str()).map(localize) {
                    f["value"] = json!(s);
                }
            }
        }
    }
    v
}

/// Dosya biçimini tespit eder: "dxf", "dwg:<sürüm>", "unknown"
pub fn detect(bytes: &[u8]) -> String {
    if bytes.len() >= 6 && &bytes[0..2] == b"AC" && bytes[2..6].iter().all(|b| b.is_ascii_digit()) {
        return format!("dwg:{}", String::from_utf8_lossy(&bytes[0..6]));
    }
    let n = bytes.len().min(4096);
    let head = String::from_utf8_lossy(&bytes[..n]);
    if head.starts_with("AutoCAD Binary DXF") || (head.contains("SECTION") && (head.contains("HEADER") || head.contains("ENTITIES") || head.contains("TABLES"))) {
        return "dxf".into();
    }
    "unknown".into()
}

/// Bayt dizisinden çizim açar. Hata olursa null döner ve `err` doldurulur.
#[no_mangle]
pub extern "C" fn cg_open(data: *const u8, len: usize, err: *mut *mut c_char) -> *mut Engine {
    let r = catch_unwind(AssertUnwindSafe(|| -> Result<Engine, String> {
        let bytes = unsafe { std::slice::from_raw_parts(data, len) };
        let fmt = detect(bytes);
        if fmt.starts_with("dwg:") {
            let doc = crate::dwg::read_dwg(bytes).map_err(|e| if e.contains("DWG") { e } else { format!("DWG dosyası okunamadı: {}", e) })?;
            return Ok(Engine::new(doc));
        }
        if fmt != "dxf" {
            return Err("Dosya biçimi tanınmadı. DXF veya DWG dosyası seçin.".into());
        }
        let doc = read_dxf(bytes).map_err(|e| e.0)?;
        Ok(Engine::new(doc))
    }));
    match r {
        Ok(Ok(e)) => Box::into_raw(Box::new(e)),
        Ok(Err(m)) => {
            if !err.is_null() {
                unsafe { *err = to_c(localize(&m)) };
            }
            std::ptr::null_mut()
        }
        Err(_) => {
            if !err.is_null() {
                unsafe { *err = to_c(localize("Dosya okunurken beklenmeyen bir hata oluştu (dosya bozuk olabilir).")) };
            }
            std::ptr::null_mut()
        }
    }
}

/// Boş yeni çizim
#[no_mangle]
pub extern "C" fn cg_new() -> *mut Engine {
    Box::into_raw(Box::new(Engine::new(Document::new_drawing())))
}

#[no_mangle]
pub extern "C" fn cg_free(h: *mut Engine) {
    if !h.is_null() {
        unsafe {
            drop(Box::from_raw(h));
        }
    }
}

fn eng<'a>(h: *mut Engine) -> &'a mut Engine {
    unsafe { &mut *h }
}

/// Sahnenin ikili kodlaması
#[no_mangle]
pub extern "C" fn cg_scene(h: *mut Engine, out_len: *mut usize) -> *mut u8 {
    let r = catch_unwind(AssertUnwindSafe(|| scene::build_scene(&eng(h).doc)));
    bytes_out(r.unwrap_or_default(), out_len)
}

/// 3B tel kafes ikili kodlaması
#[no_mangle]
pub extern "C" fn cg_wire(h: *mut Engine, out_len: *mut usize) -> *mut u8 {
    let r = catch_unwind(AssertUnwindSafe(|| view3d::encode_wire(&view3d::build_wire(&eng(h).doc))));
    bytes_out(r.unwrap_or_default(), out_len)
}

/// Seçili nesnelerin vurgulama segmentleri: f64 x1,y1,x2,y2...
#[no_mangle]
pub extern "C" fn cg_selection_segments(h: *mut Engine, out_len: *mut usize) -> *mut u8 {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let en = eng(h);
        let tol = {
            let b = scene::estimate_extents(&en.doc);
            if b.is_empty() {
                0.01
            } else {
                b.diagonal() * 2e-5
            }
        };
        let mut out: Vec<u8> = vec![];
        let sel = en.selection.clone();
        let mut total = 0usize;
        for id in sel {
            if let Some(e) = en.doc.entity(id) {
                for (a, b) in scene::entity_segments(&en.doc, e, tol) {
                    for v in [a.x, a.y, b.x, b.y] {
                        out.extend_from_slice(&v.to_le_bytes());
                    }
                    total += 1;
                    if total > 500_000 {
                        return out;
                    }
                }
            }
        }
        out
    }));
    bytes_out(r.unwrap_or_default(), out_len)
}

/// DXF olarak kaydet. Uyarılar JSON dizi olarak `warnings`'e yazılır.
#[no_mangle]
pub extern "C" fn cg_save_dxf(h: *mut Engine, out_len: *mut usize, warnings: *mut *mut c_char) -> *mut u8 {
    let r = catch_unwind(AssertUnwindSafe(|| write_dxf(&eng(h).doc)));
    match r {
        Ok(res) => {
            if !warnings.is_null() {
                let w: Vec<String> = res.warnings.iter().map(|w| localize(w)).collect();
                unsafe { *warnings = to_c(serde_json::to_string(&w).unwrap_or_else(|_| "[]".into())) };
            }
            eng(h).dirty = false;
            bytes_out(res.data, out_len)
        }
        Err(_) => {
            if !warnings.is_null() {
                unsafe { *warnings = to_c(json!([localize("Kaydetme sırasında beklenmeyen hata")]).to_string()) };
            }
            bytes_out(vec![], out_len)
        }
    }
}

/// JSON komut çalıştırır. Sonuç: {"ok":bool, "error"?:str, "data"?:..., durum alanları}
#[no_mangle]
pub extern "C" fn cg_command(h: *mut Engine, cmd: *const c_char) -> *mut c_char {
    let s = unsafe { CStr::from_ptr(cmd) }.to_string_lossy().to_string();
    let r = catch_unwind(AssertUnwindSafe(|| run(eng(h), &s)));
    let v = match r {
        Ok(v) => v,
        Err(_) => json!({"ok": false, "error": localize("Komut çalışırken beklenmeyen bir hata oluştu.")}),
    };
    to_c(v.to_string())
}

fn p2(v: &Value, k: &str) -> Result<V2, EditError> {
    let a = v.get(k).ok_or_else(|| EditError(format!("'{}' eksik", k)))?;
    let x = a.get(0).and_then(|x| x.as_f64()).ok_or_else(|| EditError(format!("'{}' geçersiz", k)))?;
    let y = a.get(1).and_then(|x| x.as_f64()).ok_or_else(|| EditError(format!("'{}' geçersiz", k)))?;
    Ok(V2::new(x, y))
}

fn pts(v: &Value, k: &str) -> Result<Vec<V2>, EditError> {
    let a = v.get(k).and_then(|a| a.as_array()).ok_or_else(|| EditError(format!("'{}' eksik", k)))?;
    a.iter()
        .map(|p| {
            let x = p.get(0).and_then(|x| x.as_f64());
            let y = p.get(1).and_then(|x| x.as_f64());
            match (x, y) {
                (Some(x), Some(y)) => Ok(V2::new(x, y)),
                _ => Err(EditError("nokta geçersiz".into())),
            }
        })
        .collect()
}

fn f(v: &Value, k: &str) -> Result<f64, EditError> {
    v.get(k).and_then(|x| x.as_f64()).ok_or_else(|| EditError(format!("'{}' eksik", k)))
}

fn ids(v: &Value, en: &Engine) -> Vec<Id> {
    match v.get("ids").and_then(|a| a.as_array()) {
        Some(a) => a.iter().filter_map(|x| x.as_u64()).collect(),
        None => en.selection.clone(),
    }
}

fn state(en: &Engine) -> Value {
    json!({
        "revision": en.revision,
        "can_undo": en.can_undo(),
        "can_redo": en.can_redo(),
        "undo_label": en.undo_label().map(localize),
        "redo_label": en.redo_label().map(localize),
        "dirty": en.dirty,
        "selection": en.selection,
        "current_layer": en.doc.current_layer,
    })
}

fn run(en: &mut Engine, s: &str) -> Value {
    let v: Value = match serde_json::from_str(s) {
        Ok(v) => v,
        Err(e) => return json!({"ok": false, "error": format!("Geçersiz komut: {}", e)}),
    };
    let op = v.get("op").and_then(|x| x.as_str()).unwrap_or("");
    let res: Result<Value, EditError> = (|| {
        Ok(match op {
            "state" => Value::Null,
            "info" => info(en),
            "line" => json!(en.add_line(p2(&v, "a")?, p2(&v, "b")?)?),
            "polyline" => json!(en.add_polyline(&pts(&v, "points")?, v.get("closed").and_then(|x| x.as_bool()).unwrap_or(false))?),
            "rect" => json!(en.add_rect(p2(&v, "a")?, p2(&v, "b")?)?),
            "circle" => json!(en.add_circle(p2(&v, "c")?, f(&v, "r")?)?),
            "arc3p" => json!(en.add_arc_3p(p2(&v, "a")?, p2(&v, "m")?, p2(&v, "b")?)?),
            "text" => json!(en.add_text(p2(&v, "p")?, f(&v, "h")?, rad(v.get("rotation").and_then(|x| x.as_f64()).unwrap_or(0.0)), v.get("text").and_then(|x| x.as_str()).unwrap_or(""))?),
            "point" => json!(en.add_point(p2(&v, "p")?)?),
            "dimension" => json!(en.add_aligned_dimension(
                p2(&v, "a")?,
                p2(&v, "b")?,
                p2(&v, "c")?,
                v.get("h").and_then(|x| x.as_f64()).unwrap_or(0.0),
                v.get("precision").and_then(|x| x.as_u64()).unwrap_or(2) as usize
            )?),
            "delete" => {
                let ids = ids(&v, en);
                json!(en.delete(&ids)?)
            }
            "move" => {
                let ids = ids(&v, en);
                en.move_by(&ids, p2(&v, "d")?)?;
                Value::Null
            }
            "copy" => {
                let ids = ids(&v, en);
                json!(en.copy_by(&ids, p2(&v, "d")?)?)
            }
            "rotate" => {
                let ids = ids(&v, en);
                en.rotate(&ids, p2(&v, "base")?, rad(f(&v, "angle")?))?;
                Value::Null
            }
            "scale" => {
                let ids = ids(&v, en);
                en.scale(&ids, p2(&v, "base")?, f(&v, "factor")?)?;
                Value::Null
            }
            "mirror" => {
                let ids = ids(&v, en);
                json!(en.mirror(&ids, p2(&v, "a")?, p2(&v, "b")?, v.get("keep").and_then(|x| x.as_bool()).unwrap_or(false))?)
            }
            "undo" => json!(en.undo()?),
            "redo" => json!(en.redo()?),
            "pick" => {
                let id = en.pick(p2(&v, "p")?, f(&v, "tol")?);
                let add = v.get("add").and_then(|x| x.as_bool()).unwrap_or(false);
                match id {
                    Some(id) => {
                        if add {
                            if let Some(i) = en.selection.iter().position(|x| *x == id) {
                                en.selection.remove(i);
                            } else {
                                en.selection.push(id);
                            }
                        } else {
                            en.selection = vec![id];
                        }
                    }
                    None => {
                        if !add {
                            en.selection.clear();
                        }
                    }
                }
                json!(id)
            }
            "window" => {
                let found = en.select_window(p2(&v, "a")?, p2(&v, "b")?, v.get("crossing").and_then(|x| x.as_bool()).unwrap_or(false));
                if v.get("add").and_then(|x| x.as_bool()).unwrap_or(false) {
                    for id in &found {
                        if !en.selection.contains(id) {
                            en.selection.push(*id);
                        }
                    }
                } else {
                    en.selection = found.clone();
                }
                json!(found.len())
            }
            "select" => {
                en.selection = ids(&v, en);
                Value::Null
            }
            "select_all" => {
                let vis: Vec<Id> = en.doc.entities.iter().filter(|e| en.doc.layers.get(&e.c.layer).map(|l| l.visible() && !l.locked).unwrap_or(true)).map(|e| e.c.id).collect();
                en.selection = vis;
                json!(en.selection.len())
            }
            "clear_selection" => {
                en.selection.clear();
                Value::Null
            }
            "snap" => match en.snap(p2(&v, "p")?, f(&v, "tol")?) {
                Some((p, k)) => json!({"x": p.x, "y": p.y, "kind": localize(k.name())}),
                None => Value::Null,
            },
            "props" => {
                let ids = ids(&v, en);
                if ids.len() == 1 {
                    let e = en.doc.entity(ids[0]).ok_or_else(|| EditError("Nesne bulunamadı.".into()))?;
                    localize_props(props::get_props(&en.doc, e))
                } else {
                    let mut types: std::collections::BTreeMap<String, usize> = Default::default();
                    for id in &ids {
                        if let Some(e) = en.doc.entity(*id) {
                            *types.entry(localize(e.display_name())).or_default() += 1;
                        }
                    }
                    json!({"multiple": ids.len(), "types": types})
                }
            }
            "set_prop" => {
                let id = v.get("id").and_then(|x| x.as_u64()).ok_or_else(|| EditError("'id' eksik".into()))?;
                let key = v.get("key").and_then(|x| x.as_str()).unwrap_or("");
                let val = v.get("value").cloned().unwrap_or(Value::Null);
                let e = en.doc.entity(id).ok_or_else(|| EditError("Nesne bulunamadı.".into()))?.clone();
                let ne = props::set_prop(&e, key, &val).map_err(|e| EditError(e.0))?;
                en.replace("Özellik değiştir", ne)?;
                Value::Null
            }
            "set_prop_many" => {
                // katman / renk gibi ortak özellikleri çoklu seçimde uygula
                let ids = ids(&v, en);
                let key = v.get("key").and_then(|x| x.as_str()).unwrap_or("").to_string();
                let val = v.get("value").cloned().unwrap_or(Value::Null);
                if !matches!(key.as_str(), "layer" | "aci" | "linetype") {
                    return Err(EditError("Bu özellik çoklu seçimde değiştirilemez.".into()));
                }
                for id in ids {
                    let e = en.doc.entity(id).ok_or_else(|| EditError("Nesne bulunamadı.".into()))?.clone();
                    let ne = props::set_prop(&e, &key, &val).map_err(|e| EditError(e.0))?;
                    en.replace("Özellik değiştir", ne)?;
                }
                Value::Null
            }
            "layers" => {
                let counts = en.layer_entity_counts();
                let list: Vec<Value> = en
                    .doc
                    .layers
                    .iter()
                    .map(|l| {
                        json!({
                            "name": l.name, "argb": l.argb(), "aci": l.aci, "on": l.on, "frozen": l.frozen,
                            "locked": l.locked, "linetype": l.linetype,
                            "count": counts.get(&l.name.to_uppercase()).copied().unwrap_or(0),
                            "current": l.name.eq_ignore_ascii_case(&en.doc.current_layer),
                        })
                    })
                    .collect();
                json!(list)
            }
            "layer_flags" => {
                let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("");
                en.set_layer_flags(name, v.get("on").and_then(|x| x.as_bool()), v.get("locked").and_then(|x| x.as_bool()), v.get("frozen").and_then(|x| x.as_bool()))?;
                Value::Null
            }
            "all_layers_on" => {
                let on = v.get("on").and_then(|x| x.as_bool()).unwrap_or(true);
                let names: Vec<String> = en.doc.layers.iter().map(|l| l.name.clone()).collect();
                for n in names {
                    if !on && n.eq_ignore_ascii_case(&en.doc.current_layer) {
                        continue;
                    }
                    en.set_layer_flags(&n, Some(on), None, None)?;
                }
                Value::Null
            }
            "current_layer" => {
                en.set_current_layer(v.get("name").and_then(|x| x.as_str()).unwrap_or(""))?;
                Value::Null
            }
            "add_layer" => {
                en.add_layer(v.get("name").and_then(|x| x.as_str()).unwrap_or(""), v.get("aci").and_then(|x| x.as_i64()).unwrap_or(7) as i32)?;
                Value::Null
            }
            "layer_color" => {
                en.set_layer_color(v.get("name").and_then(|x| x.as_str()).unwrap_or(""), v.get("aci").and_then(|x| x.as_i64()).unwrap_or(7) as i32)?;
                Value::Null
            }
            "measure" => props::measure(&pts(&v, "points")?),
            "set_units" => {
                en.doc.ins_units = v.get("units").and_then(|x| x.as_i64()).unwrap_or(4) as i32;
                en.dirty = true;
                Value::Null
            }
            other => return Err(EditError(format!("Bilinmeyen komut: {}", other))),
        })
    })();
    match res {
        Ok(data) => {
            let mut o = json!({"ok": true, "data": data});
            o.as_object_mut().unwrap().extend(state(en).as_object().unwrap().clone());
            o
        }
        Err(e) => {
            let mut o = json!({"ok": false, "error": localize(&e.0)});
            o.as_object_mut().unwrap().extend(state(en).as_object().unwrap().clone());
            o
        }
    }
}

fn info(en: &Engine) -> Value {
    let d = &en.doc;
    let stats: Vec<Value> = d.entity_stats().into_iter().map(|(k, v)| json!([k, v])).collect();
    let ext = scene::estimate_extents(d);
    json!({
        "version": d.version,
        "version_name": d.version_name(),
        "codepage": d.codepage,
        "units": d.ins_units,
        "units_name": localize(units_name(d.ins_units)),
        "layers": d.layers.len(),
        "blocks": d.blocks.iter().filter(|b| !b.is_anonymous()).count(),
        "entities": d.entities.len(),
        "stats": stats,
        "warnings": d.warnings.iter().map(|w| localize(w)).collect::<Vec<_>>(),
        "source": d.source_format,
        "extents": if ext.is_empty() { Value::Null } else { json!([ext.min_x, ext.min_y, ext.max_x, ext.max_y]) },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn command_roundtrip() {
        let mut en = Engine::new(Document::new_drawing());
        let r = run(&mut en, r#"{"op":"line","a":[0,0],"b":[10,0]}"#);
        assert_eq!(r["ok"], true);
        let id = r["data"].as_u64().unwrap();
        let r = run(&mut en, &format!(r#"{{"op":"set_prop","id":{},"key":"length","value":20}}"#, id));
        assert_eq!(r["ok"], true, "{}", r);
        let r = run(&mut en, &format!(r#"{{"op":"props","ids":[{}]}}"#, id));
        let len = r["data"]["fields"].as_array().unwrap().iter().find(|f| f["key"] == "length").unwrap()["value"].as_f64().unwrap();
        assert!((len - 20.0).abs() < 1e-9);
        let r = run(&mut en, r#"{"op":"undo"}"#);
        assert_eq!(r["can_redo"], true);
        let r = run(&mut en, r#"{"op":"nope"}"#);
        assert_eq!(r["ok"], false);
        let r = run(&mut en, r#"{"op":"circle","c":[0,0],"r":-1}"#);
        assert_eq!(r["ok"], false);
    }
    #[test]
    fn broken_dwg_is_reported_honestly() {
        let data = b"AC1032\0\0\0\0\0\0";
        let mut err: *mut c_char = std::ptr::null_mut();
        let h = cg_open(data.as_ptr(), data.len(), &mut err);
        assert!(h.is_null());
        let msg = unsafe { CStr::from_ptr(err) }.to_string_lossy().to_string();
        assert!(msg.contains("DWG"));
        cg_string_free(err);
    }
}
