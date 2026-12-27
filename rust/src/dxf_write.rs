//! DXF yazıcı: AutoCAD 2000 (AC1015) ASCII DXF üretir.
//!
//! Türkçe ve diğer ASCII dışı karakterler \U+XXXX kaçışlarıyla yazılır; bu
//! sayede dosya hangi kod sayfasıyla açılırsa açılsın metinler bozulmaz.

use crate::colors::*;
use crate::geom::*;
use crate::model::*;
use crate::text::{encode_cad_escapes, plain_to_mtext};
use std::fmt::Write as _;

pub struct DxfWriteResult {
    pub data: Vec<u8>,
    /// Yazılamayan nesneler vb.
    pub warnings: Vec<String>,
}

struct Wr {
    out: String,
    next: u64,
    warnings: Vec<String>,
}

impl Wr {
    fn h(&mut self) -> u64 {
        let v = self.next;
        self.next += 1;
        v
    }
    fn g(&mut self, code: i32, v: &str) {
        let _ = writeln!(self.out, "{:>3}\n{}", code, v);
    }
    fn s(&mut self, code: i32, v: &str) {
        let e = encode_cad_escapes(v);
        self.g(code, &e);
    }
    fn i(&mut self, code: i32, v: i64) {
        let _ = writeln!(self.out, "{:>3}\n{}", code, v);
    }
    fn f(&mut self, code: i32, v: f64) {
        let v = if v.is_finite() { v } else { 0.0 };
        let _ = writeln!(self.out, "{:>3}\n{:?}", code, v);
    }
    fn hx(&mut self, code: i32, v: u64) {
        let _ = writeln!(self.out, "{:>3}\n{:X}", code, v);
    }
    fn p(&mut self, code: i32, p: V3) {
        self.f(code, p.x);
        self.f(code + 10, p.y);
        self.f(code + 20, p.z);
    }
    fn p2(&mut self, code: i32, p: V2) {
        self.f(code, p.x);
        self.f(code + 10, p.y);
    }
    fn extrusion(&mut self, n: V3) {
        if !n.is_default_extrusion() || n.len() == 0.0 {
            if n.len() > 0.0 {
                self.p(210, n);
            }
        }
    }
}

fn lt_name_out(name: &str) -> String {
    match name.to_uppercase().as_str() {
        "BYLAYER" => "ByLayer".into(),
        "BYBLOCK" => "ByBlock".into(),
        "CONTINUOUS" => "Continuous".into(),
        _ => name.to_string(),
    }
}

pub fn write_dxf(doc: &Document) -> DxfWriteResult {
    let mut w = Wr { out: String::with_capacity(1 << 20), next: 0x30, warnings: vec![] };

    // Sabit tutamaçlar
    let root_dict = w.h();
    let group_dict = w.h();
    let layout_dict = w.h();
    let t_vport = w.h();
    let t_ltype = w.h();
    let t_layer = w.h();
    let t_style = w.h();
    let t_view = w.h();
    let t_ucs = w.h();
    let t_appid = w.h();
    let t_dimstyle = w.h();
    let t_brec = w.h();
    let br_model = w.h();
    let br_paper = w.h();
    let layout_model = w.h();
    let layout_paper = w.h();

    // Yazılacak bloklar
    let blocks: Vec<&Block> = doc.blocks.iter().filter(|b| !b.is_layout() && !b.is_xref()).collect();
    let block_handles: Vec<(u64, u64, u64)> = blocks.iter().map(|_| (w.h(), w.h(), w.h())).collect(); // (record, BLOCK, ENDBLK)

    // ------------------------------------------------------------ HEADER
    let mut ext = BBox::EMPTY;
    {
        let mut sb = crate::scene::SceneBuilder::new(doc);
        sb.build_all();
        ext = if sb.ext.is_empty() { ext } else { sb.ext };
    }
    if ext.is_empty() {
        ext = BBox::new(0.0, 0.0, 100.0, 100.0);
    }
    let mut body = Wr { out: String::new(), next: 0, warnings: vec![] };
    std::mem::swap(&mut body.out, &mut w.out);

    // Önce gövdeyi yaz (tutamaç tohumunu bilmek için), sonra başlığı başa ekle.
    // TABLES
    w.g(0, "SECTION");
    w.g(2, "CLASSES");
    w.g(0, "ENDSEC");
    w.g(0, "SECTION");
    w.g(2, "TABLES");

    // VPORT
    table_head(&mut w, "VPORT", t_vport, 1);
    let vh = w.h();
    w.g(0, "VPORT");
    w.hx(5, vh);
    w.hx(330, t_vport);
    w.g(100, "AcDbSymbolTableRecord");
    w.g(100, "AcDbViewportTableRecord");
    w.g(2, "*Active");
    w.i(70, 0);
    w.p2(10, V2::new(0.0, 0.0));
    w.p2(11, V2::new(1.0, 1.0));
    let c = ext.center();
    w.p2(12, c);
    w.p2(13, V2::ZERO);
    w.p2(14, V2::new(10.0, 10.0));
    w.p2(15, V2::new(10.0, 10.0));
    w.p(16, V3::Z);
    w.p(17, V3::ZERO);
    w.f(40, ext.height().max(ext.width() / 1.5).max(1.0) * 1.1);
    w.f(41, 1.5);
    w.f(42, 50.0);
    w.f(43, 0.0);
    w.f(44, 0.0);
    w.f(50, 0.0);
    w.f(51, 0.0);
    w.i(71, 0);
    w.i(72, 100);
    w.i(73, 1);
    w.i(74, 3);
    w.i(75, 0);
    w.i(76, 0);
    w.i(77, 0);
    w.i(78, 0);
    w.g(0, "ENDTAB");

    // LTYPE
    let lts: Vec<&Linetype> = doc.linetypes.iter().collect();
    table_head(&mut w, "LTYPE", t_ltype, lts.len());
    for lt in &lts {
        let h = w.h();
        w.g(0, "LTYPE");
        w.hx(5, h);
        w.hx(330, t_ltype);
        w.g(100, "AcDbSymbolTableRecord");
        w.g(100, "AcDbLinetypeTableRecord");
        w.s(2, &lt_name_out(&lt.name));
        w.i(70, 0);
        w.s(3, &lt.description);
        w.i(72, 65);
        w.i(73, lt.pattern.len() as i64);
        w.f(40, lt.total());
        for e in &lt.pattern {
            w.f(49, *e);
            w.i(74, 0);
        }
    }
    w.g(0, "ENDTAB");

    // LAYER
    table_head(&mut w, "LAYER", t_layer, doc.layers.len());
    for l in doc.layers.iter() {
        let h = w.h();
        w.g(0, "LAYER");
        w.hx(5, h);
        w.hx(330, t_layer);
        w.g(100, "AcDbSymbolTableRecord");
        w.g(100, "AcDbLayerTableRecord");
        w.s(2, &l.name);
        let mut flags = 0;
        if l.frozen {
            flags |= 1;
        }
        if l.locked {
            flags |= 4;
        }
        w.i(70, flags);
        let aci = l.aci.clamp(1, 255) as i64;
        w.i(62, if l.on { aci } else { -aci });
        if let Some(tc) = l.true_color {
            w.i(420, (tc & 0xFF_FFFF) as i64);
        }
        let lt = if doc.linetypes.contains(&l.linetype) { lt_name_out(&l.linetype) } else { "Continuous".into() };
        w.s(6, &lt);
        if !l.plot {
            w.i(290, 0);
        }
        w.i(370, l.lineweight as i64);
    }
    w.g(0, "ENDTAB");

    // STYLE
    table_head(&mut w, "STYLE", t_style, doc.styles.len());
    for s in doc.styles.iter() {
        let h = w.h();
        w.g(0, "STYLE");
        w.hx(5, h);
        w.hx(330, t_style);
        w.g(100, "AcDbSymbolTableRecord");
        w.g(100, "AcDbTextStyleTableRecord");
        w.s(2, &s.name);
        w.i(70, 0);
        w.f(40, s.height);
        w.f(41, s.width_factor);
        w.f(50, deg(s.oblique));
        w.i(71, 0);
        w.f(42, 2.5);
        w.s(3, if s.font.is_empty() { "txt" } else { &s.font });
        w.s(4, &s.big_font);
    }
    w.g(0, "ENDTAB");

    table_head(&mut w, "VIEW", t_view, 0);
    w.g(0, "ENDTAB");
    table_head(&mut w, "UCS", t_ucs, 0);
    w.g(0, "ENDTAB");

    table_head(&mut w, "APPID", t_appid, 1);
    let ah = w.h();
    w.g(0, "APPID");
    w.hx(5, ah);
    w.hx(330, t_appid);
    w.g(100, "AcDbSymbolTableRecord");
    w.g(100, "AcDbRegAppTableRecord");
    w.g(2, "ACAD");
    w.i(70, 0);
    w.g(0, "ENDTAB");

    // DIMSTYLE
    w.g(0, "TABLE");
    w.g(2, "DIMSTYLE");
    w.hx(5, t_dimstyle);
    w.hx(330, 0);
    w.g(100, "AcDbSymbolTable");
    w.i(70, 1);
    w.g(100, "AcDbDimStyleTable");
    w.i(71, 0);
    let dh = w.h();
    w.g(0, "DIMSTYLE");
    w.hx(105, dh);
    w.hx(330, t_dimstyle);
    w.g(100, "AcDbSymbolTableRecord");
    w.g(100, "AcDbDimStyleTableRecord");
    w.g(2, "Standard");
    w.i(70, 0);
    w.g(0, "ENDTAB");

    // BLOCK_RECORD
    table_head(&mut w, "BLOCK_RECORD", t_brec, 2 + blocks.len());
    for (name, h, lay) in [("*Model_Space", br_model, layout_model), ("*Paper_Space", br_paper, layout_paper)] {
        w.g(0, "BLOCK_RECORD");
        w.hx(5, h);
        w.hx(330, t_brec);
        w.g(100, "AcDbSymbolTableRecord");
        w.g(100, "AcDbBlockTableRecord");
        w.g(2, name);
        w.hx(340, lay);
    }
    for (b, (rh, _, _)) in blocks.iter().zip(&block_handles) {
        w.g(0, "BLOCK_RECORD");
        w.hx(5, *rh);
        w.hx(330, t_brec);
        w.g(100, "AcDbSymbolTableRecord");
        w.g(100, "AcDbBlockTableRecord");
        w.s(2, &b.name);
        w.hx(340, 0);
    }
    w.g(0, "ENDTAB");
    w.g(0, "ENDSEC");

    // ------------------------------------------------------------ BLOCKS
    w.g(0, "SECTION");
    w.g(2, "BLOCKS");
    for (name, rh, paper) in [("*Model_Space", br_model, false), ("*Paper_Space", br_paper, true)] {
        let (bh, eh) = (w.h(), w.h());
        block_begin(&mut w, name, bh, rh, 0, V3::ZERO, paper);
        block_end(&mut w, eh, rh, paper);
    }
    for (b, (rh, bh, eh)) in blocks.iter().zip(&block_handles) {
        block_begin(&mut w, &b.name, *bh, *rh, b.flags, b.base, false);
        for e in &b.entities {
            write_entity(&mut w, doc, e, *rh, false);
        }
        block_end(&mut w, *eh, *rh, false);
    }
    w.g(0, "ENDSEC");

    // ---------------------------------------------------------- ENTITIES
    w.g(0, "SECTION");
    w.g(2, "ENTITIES");
    for e in &doc.entities {
        write_entity(&mut w, doc, e, br_model, false);
    }
    for e in &doc.paper {
        write_entity(&mut w, doc, e, br_paper, true);
    }
    w.g(0, "ENDSEC");

    // ----------------------------------------------------------- OBJECTS
    w.g(0, "SECTION");
    w.g(2, "OBJECTS");
    w.g(0, "DICTIONARY");
    w.hx(5, root_dict);
    w.hx(330, 0);
    w.g(100, "AcDbDictionary");
    w.i(281, 1);
    w.g(3, "ACAD_GROUP");
    w.hx(350, group_dict);
    w.g(3, "ACAD_LAYOUT");
    w.hx(350, layout_dict);
    w.g(0, "DICTIONARY");
    w.hx(5, group_dict);
    w.hx(330, root_dict);
    w.g(100, "AcDbDictionary");
    w.i(281, 1);
    w.g(0, "DICTIONARY");
    w.hx(5, layout_dict);
    w.hx(330, root_dict);
    w.g(100, "AcDbDictionary");
    w.i(281, 1);
    w.g(3, "Layout1");
    w.hx(350, layout_paper);
    w.g(3, "Model");
    w.hx(350, layout_model);
    write_layout(&mut w, layout_model, layout_dict, "Model", br_model, 0, &ext);
    write_layout(&mut w, layout_paper, layout_dict, "Layout1", br_paper, 1, &BBox::new(0.0, 0.0, 420.0, 297.0));
    w.g(0, "ENDSEC");
    w.g(0, "EOF");

    // Başlık
    let seed = w.next;
    let mut head = Wr { out: String::new(), next: 0, warnings: vec![] };
    head.g(0, "SECTION");
    head.g(2, "HEADER");
    head.g(9, "$ACADVER");
    head.g(1, "AC1015");
    head.g(9, "$ACADMAINTVER");
    head.i(70, 6);
    head.g(9, "$DWGCODEPAGE");
    head.g(3, "ANSI_1252");
    head.g(9, "$INSBASE");
    head.p(10, doc.ins_base);
    head.g(9, "$EXTMIN");
    head.p(10, V3::new(ext.min_x, ext.min_y, 0.0));
    head.g(9, "$EXTMAX");
    head.p(10, V3::new(ext.max_x, ext.max_y, 0.0));
    head.g(9, "$LTSCALE");
    head.f(40, doc.lt_scale);
    head.g(9, "$CLAYER");
    head.s(8, &doc.current_layer);
    head.g(9, "$INSUNITS");
    head.i(70, doc.ins_units as i64);
    head.g(9, "$MEASUREMENT");
    head.i(70, if matches!(doc.ins_units, 1 | 2 | 3 | 10) { 0 } else { 1 });
    head.g(9, "$HANDSEED");
    head.hx(5, seed);
    head.g(0, "ENDSEC");

    let mut out = head.out;
    out.push_str(&w.out);
    let mut warnings = w.warnings;
    warnings.extend(body.warnings);
    DxfWriteResult { data: out.into_bytes(), warnings }
}

fn table_head(w: &mut Wr, name: &str, h: u64, count: usize) {
    w.g(0, "TABLE");
    w.g(2, name);
    w.hx(5, h);
    w.hx(330, 0);
    w.g(100, "AcDbSymbolTable");
    w.i(70, count as i64);
}

fn block_begin(w: &mut Wr, name: &str, bh: u64, rh: u64, flags: i32, base: V3, paper: bool) {
    w.g(0, "BLOCK");
    w.hx(5, bh);
    w.hx(330, rh);
    w.g(100, "AcDbEntity");
    if paper {
        w.i(67, 1);
    }
    w.g(8, "0");
    w.g(100, "AcDbBlockBegin");
    w.s(2, name);
    w.i(70, (flags & !4) as i64);
    w.p(10, base);
    w.s(3, name);
    w.g(1, "");
}

fn block_end(w: &mut Wr, eh: u64, rh: u64, paper: bool) {
    w.g(0, "ENDBLK");
    w.hx(5, eh);
    w.hx(330, rh);
    w.g(100, "AcDbEntity");
    if paper {
        w.i(67, 1);
    }
    w.g(8, "0");
    w.g(100, "AcDbBlockEnd");
}

fn write_layout(w: &mut Wr, h: u64, owner: u64, name: &str, br: u64, order: i64, ext: &BBox) {
    w.g(0, "LAYOUT");
    w.hx(5, h);
    w.hx(330, owner);
    w.g(100, "AcDbPlotSettings");
    w.g(1, "");
    w.g(2, "none_device");
    w.g(4, "ISO_A3_(420.00_x_297.00_MM)");
    w.g(6, "");
    for c in [40, 41, 42, 43] {
        w.f(c, 7.5);
    }
    w.f(44, 420.0);
    w.f(45, 297.0);
    for c in [46, 47, 48, 49] {
        w.f(c, 0.0);
    }
    w.f(140, 0.0);
    w.f(141, 0.0);
    w.f(142, 1.0);
    w.f(143, 1.0);
    w.i(70, 688);
    w.i(72, 1);
    w.i(73, 0);
    w.i(74, 5);
    w.g(7, "");
    w.i(75, 16);
    w.f(147, 1.0);
    w.f(148, 0.0);
    w.f(149, 0.0);
    w.g(100, "AcDbLayout");
    w.g(1, name);
    w.i(70, 1);
    w.i(71, order);
    w.p2(10, V2::ZERO);
    w.p2(11, V2::new(420.0, 297.0));
    w.p(12, V3::ZERO);
    w.p(14, V3::new(ext.min_x, ext.min_y, 0.0));
    w.p(15, V3::new(ext.max_x, ext.max_y, 0.0));
    w.f(146, 0.0);
    w.p(13, V3::ZERO);
    w.p(16, V3::new(1.0, 0.0, 0.0));
    w.p(17, V3::new(0.0, 1.0, 0.0));
    w.i(76, 0);
    w.hx(330, br);
}

fn common(w: &mut Wr, doc: &Document, e: &Entity, h: u64, owner: u64, paper: bool) {
    w.hx(5, h);
    w.hx(330, owner);
    w.g(100, "AcDbEntity");
    if paper || e.c.paper {
        w.i(67, 1);
    }
    w.s(8, &e.c.layer);
    let lt = &e.c.linetype;
    if !lt.eq_ignore_ascii_case("BYLAYER") && !lt.is_empty() {
        if doc.linetypes.contains(lt) {
            w.s(6, &lt_name_out(lt));
        } else {
            w.warnings.push(format!("Çizgi tipi bulunamadı: {} (KATMANA GÖRE yazıldı)", lt));
        }
    }
    if e.c.aci != BY_LAYER {
        w.i(62, e.c.aci.clamp(0, 256) as i64);
    }
    if let Some(tc) = e.c.true_color {
        if e.c.aci == BY_LAYER {
            w.i(62, nearest_aci(true_color_to_argb(tc)) as i64);
        }
        w.i(420, (tc & 0xFF_FFFF) as i64);
    }
    if e.c.lineweight != -1 {
        w.i(370, e.c.lineweight as i64);
    }
    if (e.c.lt_scale - 1.0).abs() > 1e-12 {
        w.f(48, e.c.lt_scale);
    }
    if e.c.invisible {
        w.i(60, 1);
    }
}

fn write_entity(w: &mut Wr, doc: &Document, e: &Entity, owner: u64, paper: bool) {
    let h = w.h();
    match &e.g {
        Geom::Line { a, b } => {
            w.g(0, "LINE");
            common(w, doc, e, h, owner, paper);
            w.g(100, "AcDbLine");
            if e.c.thickness != 0.0 {
                w.f(39, e.c.thickness);
            }
            w.p(10, *a);
            w.p(11, *b);
            w.extrusion(e.c.extrusion);
        }
        Geom::Point { p } => {
            w.g(0, "POINT");
            common(w, doc, e, h, owner, paper);
            w.g(100, "AcDbPoint");
            w.p(10, *p);
            if e.c.thickness != 0.0 {
                w.f(39, e.c.thickness);
            }
            w.extrusion(e.c.extrusion);
        }
        Geom::Circle { c, r } => {
            w.g(0, "CIRCLE");
            common(w, doc, e, h, owner, paper);
            w.g(100, "AcDbCircle");
            if e.c.thickness != 0.0 {
                w.f(39, e.c.thickness);
            }
            w.p(10, *c);
            w.f(40, *r);
            w.extrusion(e.c.extrusion);
        }
        Geom::Arc { c, r, start, end } => {
            w.g(0, "ARC");
            common(w, doc, e, h, owner, paper);
            w.g(100, "AcDbCircle");
            if e.c.thickness != 0.0 {
                w.f(39, e.c.thickness);
            }
            w.p(10, *c);
            w.f(40, *r);
            w.extrusion(e.c.extrusion);
            w.g(100, "AcDbArc");
            w.f(50, deg(normalize_angle(*start)));
            w.f(51, deg(normalize_angle(*end)));
        }
        Geom::Ellipse { c, major, ratio, start, end } => {
            w.g(0, "ELLIPSE");
            common(w, doc, e, h, owner, paper);
            w.g(100, "AcDbEllipse");
            w.p(10, *c);
            w.p(11, *major);
            w.p(210, if e.c.extrusion.len() > 0.0 { e.c.extrusion } else { V3::Z });
            w.f(40, ratio.clamp(1e-6, 1.0));
            w.f(41, *start);
            w.f(42, *end);
        }
        Geom::Polyline(p) => {
            let simple = !p.is3d && p.mesh_m == 0 && p.faces.is_empty();
            if simple {
                w.g(0, "LWPOLYLINE");
                common(w, doc, e, h, owner, paper);
                w.g(100, "AcDbPolyline");
                w.i(90, p.verts.len() as i64);
                w.i(70, if p.closed { 1 } else { 0 });
                if p.const_width > 0.0 {
                    w.f(43, p.const_width);
                }
                if p.elevation != 0.0 {
                    w.f(38, p.elevation);
                }
                if e.c.thickness != 0.0 {
                    w.f(39, e.c.thickness);
                }
                let widths = p.const_width == 0.0 && p.verts.iter().any(|v| v.sw != 0.0 || v.ew != 0.0);
                for v in &p.verts {
                    w.f(10, v.p.x);
                    w.f(20, v.p.y);
                    if widths {
                        w.f(40, v.sw);
                        w.f(41, v.ew);
                    }
                    if v.bulge != 0.0 {
                        w.f(42, v.bulge);
                    }
                }
                w.extrusion(e.c.extrusion);
            } else {
                write_heavy_polyline(w, doc, e, p, h, owner, paper);
            }
        }
        Geom::Spline(s) => {
            w.g(0, "SPLINE");
            common(w, doc, e, h, owner, paper);
            w.g(100, "AcDbSpline");
            w.p(210, V3::Z);
            let mut flags = 8;
            if s.closed {
                flags |= 1;
            }
            if s.periodic {
                flags |= 2;
            }
            if s.rational {
                flags |= 4;
            }
            w.i(70, flags);
            w.i(71, s.degree.max(1) as i64);
            w.i(72, s.knots.len() as i64);
            w.i(73, s.ctrl.len() as i64);
            w.i(74, s.fit.len() as i64);
            w.f(42, 1e-10);
            w.f(43, 1e-10);
            if !s.fit.is_empty() {
                w.f(44, 1e-10);
            }
            for k in &s.knots {
                w.f(40, *k);
            }
            if s.weights.len() == s.ctrl.len() {
                for v in &s.weights {
                    w.f(41, *v);
                }
            }
            for p in &s.ctrl {
                w.p(10, *p);
            }
            for p in &s.fit {
                w.p(11, *p);
            }
        }
        Geom::Solid { pts, filled, invisible_edges, trace } => {
            if *filled {
                w.g(0, if *trace { "TRACE" } else { "SOLID" });
                common(w, doc, e, h, owner, paper);
                w.g(100, "AcDbTrace");
                for (i, p) in pts.iter().enumerate() {
                    w.p(10 + i as i32, *p);
                }
                if e.c.thickness != 0.0 {
                    w.f(39, e.c.thickness);
                }
                w.extrusion(e.c.extrusion);
            } else {
                w.g(0, "3DFACE");
                common(w, doc, e, h, owner, paper);
                w.g(100, "AcDbFace");
                for (i, p) in pts.iter().enumerate() {
                    w.p(10 + i as i32, *p);
                }
                if *invisible_edges != 0 {
                    w.i(70, *invisible_edges as i64);
                }
            }
        }
        Geom::Text(t) => {
            if t.tag.is_some() {
                // ATTRIB yalnızca INSERT altında yazılır
                write_attrib(w, doc, e, t, h, owner, paper);
            } else {
                w.g(0, "TEXT");
                common(w, doc, e, h, owner, paper);
                write_text_body(w, doc, e, t);
                w.g(100, "AcDbText");
                if t.valign != VAlign::Baseline {
                    w.i(73, t.valign as i64);
                }
            }
        }
        Geom::MText(t) => {
            w.g(0, "MTEXT");
            common(w, doc, e, h, owner, paper);
            w.g(100, "AcDbMText");
            w.p(10, t.insert);
            w.f(40, t.height);
            w.f(41, t.width);
            w.i(71, t.attachment as i64);
            w.i(72, 1);
            let content = encode_cad_escapes(&t.text);
            let chars: Vec<char> = content.chars().collect();
            let mut chunks: Vec<String> = chars.chunks(250).map(|c| c.iter().collect()).collect();
            if chunks.is_empty() {
                chunks.push(String::new());
            }
            let last = chunks.pop().unwrap();
            for c in chunks {
                w.g(3, &c);
            }
            w.g(1, &last);
            w.s(7, style_or_standard(doc, &t.style));
            w.extrusion(e.c.extrusion);
            w.p(11, V3::new(t.rotation.cos(), t.rotation.sin(), 0.0));
            w.i(73, 1);
            w.f(44, t.line_spacing);
        }
        Geom::Insert(ins) => {
            if !doc.blocks.contains(&ins.block) {
                w.warnings.push(format!("Blok tanımı yok, INSERT atlandı: {}", ins.block));
                return;
            }
            w.g(0, "INSERT");
            common(w, doc, e, h, owner, paper);
            w.g(100, "AcDbBlockReference");
            if !ins.attribs.is_empty() {
                w.i(66, 1);
            }
            w.s(2, &ins.block);
            w.p(10, ins.insert);
            if ins.sx != 1.0 {
                w.f(41, ins.sx);
            }
            if ins.sy != 1.0 {
                w.f(42, ins.sy);
            }
            if ins.sz != 1.0 {
                w.f(43, ins.sz);
            }
            if ins.rotation != 0.0 {
                w.f(50, deg(ins.rotation));
            }
            if ins.cols > 1 {
                w.i(70, ins.cols as i64);
            }
            if ins.rows > 1 {
                w.i(71, ins.rows as i64);
            }
            if ins.col_spacing != 0.0 {
                w.f(44, ins.col_spacing);
            }
            if ins.row_spacing != 0.0 {
                w.f(45, ins.row_spacing);
            }
            w.extrusion(e.c.extrusion);
            if !ins.attribs.is_empty() {
                for a in &ins.attribs {
                    write_entity(w, doc, a, h, paper);
                }
                let sh = w.h();
                w.g(0, "SEQEND");
                w.hx(5, sh);
                w.hx(330, h);
                w.g(100, "AcDbEntity");
                w.s(8, &e.c.layer);
            }
        }
        Geom::Dimension(d) => {
            if !doc.blocks.contains(&d.block) {
                w.warnings.push("Ölçünün görünüm bloğu yok, ölçü atlandı".into());
                return;
            }
            w.g(0, "DIMENSION");
            common(w, doc, e, h, owner, paper);
            w.g(100, "AcDbDimension");
            w.s(2, &d.block);
            w.p(10, d.def_pt);
            w.p(11, d.text_mid);
            w.i(70, d.dim_type as i64);
            if !d.text.is_empty() {
                w.s(1, &d.text);
            }
            w.g(3, "Standard");
            match d.dim_type & 7 {
                0 => {
                    w.g(100, "AcDbAlignedDimension");
                    w.p(13, d.p13);
                    w.p(14, d.p14);
                    w.f(50, deg(d.rotation));
                    w.g(100, "AcDbRotatedDimension");
                }
                1 => {
                    w.g(100, "AcDbAlignedDimension");
                    w.p(13, d.p13);
                    w.p(14, d.p14);
                }
                2 => {
                    w.g(100, "AcDb2LineAngularDimension");
                    w.p(13, d.p13);
                    w.p(14, d.p14);
                    w.p(15, d.p15);
                    w.p(16, d.p16);
                }
                3 => {
                    w.g(100, "AcDbDiametricDimension");
                    w.p(15, d.p15);
                    w.f(40, 0.0);
                }
                4 => {
                    w.g(100, "AcDbRadialDimension");
                    w.p(15, d.p15);
                    w.f(40, 0.0);
                }
                5 => {
                    w.g(100, "AcDb3PointAngularDimension");
                    w.p(13, d.p13);
                    w.p(14, d.p14);
                    w.p(15, d.p15);
                }
                _ => {
                    w.g(100, "AcDbOrdinateDimension");
                    w.p(13, d.p13);
                    w.p(14, d.p14);
                }
            }
        }
        Geom::Leader { verts, arrow, spline } => {
            if verts.len() < 2 {
                return;
            }
            w.g(0, "LEADER");
            common(w, doc, e, h, owner, paper);
            w.g(100, "AcDbLeader");
            w.g(3, "Standard");
            w.i(71, *arrow as i64);
            w.i(72, *spline as i64);
            w.i(73, 3);
            w.i(74, 0);
            w.i(75, 0);
            w.f(40, 0.0);
            w.f(41, 0.0);
            w.i(76, verts.len() as i64);
            for v in verts {
                w.p(10, *v);
            }
        }
        Geom::XLine { base, dir, ray } => {
            w.g(0, if *ray { "RAY" } else { "XLINE" });
            common(w, doc, e, h, owner, paper);
            w.g(100, if *ray { "AcDbRay" } else { "AcDbXline" });
            w.p(10, *base);
            w.p(11, dir.norm());
        }
        Geom::Hatch(hd) => {
            w.g(0, "HATCH");
            common(w, doc, e, h, owner, paper);
            w.g(100, "AcDbHatch");
            w.p(10, V3::new(0.0, 0.0, hd.elevation));
            w.p(210, if e.c.extrusion.len() > 0.0 { e.c.extrusion } else { V3::Z });
            let solid = hd.solid || hd.gradient || hd.lines.is_empty();
            w.s(2, if solid { "SOLID" } else if hd.pattern.is_empty() { "USER" } else { &hd.pattern });
            w.i(70, solid as i64);
            w.i(71, 0);
            w.i(91, hd.loops.len() as i64);
            for l in &hd.loops {
                let mut pts = l.pts.clone();
                if pts.len() > 2 && pts[0].dist(*pts.last().unwrap()) < 1e-9 {
                    pts.pop();
                }
                w.i(92, ((l.flags & !2) | 2) as i64);
                w.i(72, 0);
                w.i(73, 1);
                w.i(93, pts.len() as i64);
                for p in &pts {
                    w.p2(10, *p);
                }
                w.i(97, 0);
            }
            w.i(75, 0);
            w.i(76, 1);
            if !solid {
                w.f(52, deg(hd.angle));
                w.f(41, if hd.scale == 0.0 { 1.0 } else { hd.scale });
                w.i(77, 0);
                w.i(78, hd.lines.len() as i64);
                for pl in &hd.lines {
                    w.f(53, deg(pl.angle));
                    w.f(43, pl.base.x);
                    w.f(44, pl.base.y);
                    w.f(45, pl.offset.x);
                    w.f(46, pl.offset.y);
                    w.i(79, pl.dashes.len() as i64);
                    for d in &pl.dashes {
                        w.f(49, *d);
                    }
                }
            }
            w.i(98, 0);
        }
        Geom::Image { wipeout, .. } => {
            w.warnings.push(format!("{} nesnesi DXF'e yazılamadı (henüz desteklenmiyor)", if *wipeout { "WIPEOUT" } else { "IMAGE" }));
        }
        Geom::Unsupported { name } => {
            w.warnings.push(format!("{} nesnesi okunamadığı için kaydedilmedi", name));
        }
    }
}

fn style_or_standard<'a>(doc: &Document, s: &'a str) -> &'a str {
    if doc.styles.contains(s) {
        s
    } else {
        "Standard"
    }
}

fn write_text_body(w: &mut Wr, doc: &Document, e: &Entity, t: &TextData) {
    w.g(100, "AcDbText");
    if e.c.thickness != 0.0 {
        w.f(39, e.c.thickness);
    }
    w.p(10, t.insert);
    w.f(40, t.height);
    w.s(1, &t.text);
    if t.rotation != 0.0 {
        w.f(50, deg(normalize_angle(t.rotation)));
    }
    if t.width_factor != 1.0 {
        w.f(41, t.width_factor);
    }
    if t.oblique != 0.0 {
        w.f(51, deg(t.oblique));
    }
    w.s(7, style_or_standard(doc, &t.style));
    let gen = (t.mirror_x as i64) * 2 + (t.mirror_y as i64) * 4;
    if gen != 0 {
        w.i(71, gen);
    }
    if t.halign != HAlign::Left {
        w.i(72, t.halign as i64);
    }
    if t.halign != HAlign::Left || t.valign != VAlign::Baseline {
        w.p(11, t.align_pt.unwrap_or(t.insert));
    }
    w.extrusion(e.c.extrusion);
}

fn write_attrib(w: &mut Wr, doc: &Document, e: &Entity, t: &TextData, h: u64, owner: u64, paper: bool) {
    w.g(0, "ATTRIB");
    common(w, doc, e, h, owner, paper);
    write_text_body(w, doc, e, t);
    w.g(100, "AcDbAttribute");
    w.s(2, t.tag.as_deref().unwrap_or("TAG"));
    w.i(70, if e.c.invisible { 1 } else { 0 });
    if t.valign != VAlign::Baseline {
        w.i(74, t.valign as i64);
    }
}

fn write_heavy_polyline(w: &mut Wr, doc: &Document, e: &Entity, p: &PolyData, h: u64, owner: u64, paper: bool) {
    let is_mesh = p.mesh_m > 0;
    let is_face = !p.faces.is_empty();
    w.g(0, "POLYLINE");
    common(w, doc, e, h, owner, paper);
    w.g(
        100,
        if is_mesh {
            "AcDbPolygonMesh"
        } else if is_face {
            "AcDbPolyFaceMesh"
        } else if p.is3d {
            "AcDb3dPolyline"
        } else {
            "AcDb2dPolyline"
        },
    );
    w.i(66, 1);
    w.p(10, V3::new(0.0, 0.0, if p.is3d { 0.0 } else { p.elevation }));
    let mut flags = 0;
    if p.closed || p.mesh_closed_m {
        flags |= 1;
    }
    if is_mesh {
        flags |= 16;
        if p.mesh_closed_n {
            flags |= 32;
        }
    } else if is_face {
        flags |= 64;
    } else if p.is3d {
        flags |= 8;
    }
    w.i(70, flags);
    if is_mesh {
        w.i(71, p.mesh_m as i64);
        w.i(72, p.mesh_n as i64);
    } else if is_face {
        w.i(71, p.verts.len() as i64);
        w.i(72, p.faces.len() as i64);
    }
    for v in &p.verts {
        let vh = w.h();
        w.g(0, "VERTEX");
        w.hx(5, vh);
        w.hx(330, h);
        w.g(100, "AcDbEntity");
        w.s(8, &e.c.layer);
        w.g(100, "AcDbVertex");
        let (sub, vf) = if is_mesh {
            ("AcDbPolygonMeshVertex", 64)
        } else if is_face {
            ("AcDbPolyFaceMeshVertex", 192)
        } else if p.is3d {
            ("AcDb3dPolylineVertex", 32)
        } else {
            ("AcDb2dVertex", 0)
        };
        w.g(100, sub);
        w.p(10, v.p);
        if !p.is3d && v.bulge != 0.0 {
            w.f(42, v.bulge);
        }
        w.i(70, vf);
    }
    for f in &p.faces {
        let vh = w.h();
        w.g(0, "VERTEX");
        w.hx(5, vh);
        w.hx(330, h);
        w.g(100, "AcDbEntity");
        w.s(8, &e.c.layer);
        w.g(100, "AcDbFaceRecord");
        w.p(10, V3::ZERO);
        w.i(70, 128);
        for (k, idx) in f.iter().enumerate() {
            if *idx != 0 {
                w.i(71 + k as i32, *idx as i64);
            }
        }
    }
    let sh = w.h();
    w.g(0, "SEQEND");
    w.hx(5, sh);
    w.hx(330, h);
    w.g(100, "AcDbEntity");
    w.s(8, &e.c.layer);
}

/// Kullanılmıyor uyarısını önlemek için: düz metin -> MTEXT dönüştürücü dışa açılır.
pub fn mtext_content(plain: &str) -> String {
    plain_to_mtext(plain)
}
