//! DWG nesnelerinin ayrıştırılması ve `Document` modeline dönüştürülmesi.

use super::bits::*;
use super::container::*;
use crate::curves::*;
use crate::geom::*;
use crate::model::*;
use crate::text::{decode_ansi, decode_cad_escapes};
use std::collections::HashMap;

const LW_TABLE: [i16; 24] = [0, 5, 9, 13, 15, 18, 20, 25, 30, 35, 40, 50, 53, 60, 70, 80, 90, 100, 106, 120, 140, 158, 200, 211];

fn lineweight(v: u8) -> i16 {
    match v {
        0..=23 => LW_TABLE[v as usize],
        29 => -1,
        30 => -2,
        31 => -3,
        _ => -1,
    }
}

// ------------------------------------------------------------ nesne okuyucu

struct Rd<'a> {
    d: BitReader<'a>,
    s: Option<BitReader<'a>>,
    h: BitReader<'a>,
    ver: Ver,
    cp: &'a str,
    handle: u64,
}

impl<'a> Rd<'a> {
    fn t(&mut self) -> String {
        if self.ver >= Ver::R2007 {
            match self.s.as_mut() {
                Some(s) => s.tu(),
                None => String::new(),
            }
        } else {
            let raw = self.d.tv_raw();
            decode_ansi(&raw, self.cp)
        }
    }

    fn href(&mut self) -> u64 {
        self.h.href(self.handle)
    }

    fn bad(&self) -> bool {
        self.d.overflow
    }

    /// CMC (tablo nesneleri)
    fn cmc(&mut self) -> (i32, Option<u32>) {
        let idx = self.d.bs() as i16 as i32;
        if self.ver >= Ver::R2004 {
            let rgb = self.d.bl();
            let fl = self.d.rc();
            if fl & 1 != 0 {
                self.t();
            }
            if fl & 2 != 0 {
                self.t();
            }
            return color_from_rgb(idx, rgb);
        }
        (idx, None)
    }
}

fn color_from_rgb(idx: i32, rgb: u32) -> (i32, Option<u32>) {
    match rgb >> 24 {
        0xC2 => (if idx != 0 && idx.abs() < 256 { idx } else { 7 }, Some(rgb & 0xFF_FFFF)),
        0xC3 => {
            let a = (rgb & 0xFF) as i32;
            (if idx < 0 { -a } else { a }, None)
        }
        0xC0 => (256, None),
        0xC1 => (0, None),
        _ => (idx, None),
    }
}

/// R2007+ dize akışını bulur. `base`: nesne verisinin başlangıç biti.
fn string_stream(d: &[u8], base: usize, bitsize: usize) -> Option<BitReader<'_>> {
    if bitsize < 1 {
        return None;
    }
    let mut start = base + bitsize - 1;
    if start >= d.len() * 8 {
        return None;
    }
    let mut r = BitReader::at(d, start, d.len() * 8);
    if !r.b() {
        return None;
    }
    start = start.checked_sub(16)?;
    r.pos = start;
    let mut size = r.rs() as usize;
    if size & 0x8000 != 0 {
        start = start.checked_sub(16)?;
        r.pos = start;
        let hi = r.rs() as usize;
        size = (size & 0x7FFF) | (hi << 15);
    }
    let s = start.checked_sub(size)?;
    Some(BitReader::at(d, s, start))
}

// ------------------------------------------------------------ sınıflar

fn read_classes(sec: &Sections) -> HashMap<u16, (String, bool)> {
    let mut out = HashMap::new();
    let d = &sec.classes[..];
    if d.len() < 24 {
        return out;
    }
    let size = le_u32(d, 16) as usize;
    let mut base = 160usize;
    if sec.ver >= Ver::R2018 || (sec.ver >= Ver::R2010 && sec.maint > 3) {
        base += 32;
    }
    let mut r = BitReader::at(d, base, ((20 + size) * 8).min(d.len() * 8).max(base));
    let mut strs = None;
    if sec.ver >= Ver::R2007 {
        let bitsize = r.rl() as usize;
        strs = string_stream(d, base, bitsize);
    }
    let cp = sec.codepage.clone();
    let ver = sec.ver;
    let text = |r: &mut BitReader, strs: &mut Option<BitReader>| -> String {
        if ver >= Ver::R2007 {
            strs.as_mut().map(|s| s.tu()).unwrap_or_default()
        } else {
            decode_ansi(&r.tv_raw(), &cp)
        }
    };
    if ver >= Ver::R2004 {
        let max = r.bs();
        r.rc();
        r.rc();
        r.b();
        let n = (max as usize).saturating_sub(499).min(5000);
        for _ in 0..n {
            let num = r.bs();
            r.bs();
            let _app = text(&mut r, &mut strs);
            let _cpp = text(&mut r, &mut strs);
            let dxf = text(&mut r, &mut strs);
            r.b();
            let item = r.bs();
            r.bl();
            r.bl();
            r.bl();
            r.bl();
            r.bl();
            if r.overflow {
                break;
            }
            out.insert(num, (dxf, item == 0x1F2));
        }
    } else {
        while r.remaining() > 32 {
            let num = r.bs();
            r.bs();
            let _app = text(&mut r, &mut strs);
            let _cpp = text(&mut r, &mut strs);
            let dxf = text(&mut r, &mut strs);
            r.b();
            let item = r.bs();
            if r.overflow || num < 500 {
                break;
            }
            out.insert(num, (dxf, item == 0x1F2));
        }
    }
    out
}

// ------------------------------------------------------------ ara yapılar

#[derive(Clone, Copy, PartialEq)]
enum PolyKind {
    P2d,
    P3d,
    Pface,
    Mesh,
}

#[derive(Clone)]
struct VertexData {
    p: V3,
    sw: f64,
    ew: f64,
    bulge: f64,
    flags: u8,
    face: Option<[i32; 4]>,
}

enum Role {
    Normal,
    Poly { kind: PolyKind, data: PolyData, flags: u16 },
    Vertex(VertexData),
    Insert,
    Attrib,
    Ignore,
}

struct EntRaw {
    e: Entity,
    entmode: u8,
    owner: u64,
    layer_h: u64,
    lt_flags: u8,
    lt_h: u64,
    style_h: u64,
    block_h: u64,
    owned: Vec<u64>,
    role: Role,
}

struct BlockHdr {
    name: String,
    base: V3,
    flags: i32,
    owned: Vec<u64>,
}

struct LayerRaw {
    l: Layer,
    lt_h: u64,
}

#[derive(Default)]
struct Store {
    layers: Vec<(u64, LayerRaw)>,
    ltypes: HashMap<u64, Linetype>,
    styles: HashMap<u64, TextStyle>,
    blocks: Vec<(u64, BlockHdr)>,
    dimstyles: HashMap<u64, String>,
    ents: HashMap<u64, EntRaw>,
    order: Vec<u64>,
    failed: usize,
    unsupported: HashMap<String, usize>,
}

// ------------------------------------------------------------ giriş noktası

pub fn build(file: &[u8], sec: &Sections) -> Result<Document, String> {
    let classes = read_classes(sec);
    let map = read_handle_map(&sec.handles);
    if map.is_empty() {
        return Err("DWG nesne haritası boş veya okunamadı.".into());
    }
    let buf: &[u8] = if sec.ver == Ver::R2000 { file } else { &sec.objects };
    let mut st = Store::default();
    for &(h, loc) in &map {
        if loc < 0 || loc as usize >= buf.len() {
            st.failed += 1;
            continue;
        }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| parse_object(buf, loc as usize, sec, &classes, h)));
        match r {
            Ok(Some(Parsed::Ent(e))) => {
                st.order.push(h);
                st.ents.insert(h, *e);
            }
            Ok(Some(Parsed::Layer(l))) => st.layers.push((h, l)),
            Ok(Some(Parsed::Ltype(l))) => {
                st.ltypes.insert(h, l);
            }
            Ok(Some(Parsed::Style(s))) => {
                st.styles.insert(h, s);
            }
            Ok(Some(Parsed::Block(b))) => st.blocks.push((h, b)),
            Ok(Some(Parsed::DimStyle(n))) => {
                st.dimstyles.insert(h, n);
            }
            Ok(Some(Parsed::Other)) => {}
            Ok(None) | Err(_) => st.failed += 1,
        }
    }
    Ok(assemble(st, sec))
}

enum Parsed {
    Ent(Box<EntRaw>),
    Layer(LayerRaw),
    Ltype(Linetype),
    Style(TextStyle),
    Block(BlockHdr),
    DimStyle(String),
    Other,
}

fn parse_object(buf: &[u8], off: usize, sec: &Sections, classes: &HashMap<u16, (String, bool)>, map_handle: u64) -> Option<Parsed> {
    let ver = sec.ver;
    let mut r = BitReader::at(buf, off * 8, buf.len() * 8);
    let size = r.ms() as usize;
    if r.overflow || size == 0 {
        return None;
    }
    let mut base = r.pos;
    let end = (base + size * 8).min(buf.len() * 8);
    let mut hend = end;
    let (ty, bitsize) = if ver >= Ver::R2010 {
        let hs = r.umc() as usize;
        base = r.pos;
        let ty = r.ot();
        let bitsize = (size * 8).checked_sub(hs)?;
        hend = (base + bitsize + hs).min(buf.len() * 8);
        (ty, bitsize)
    } else {
        let ty = r.bs();
        let bs = r.rl() as usize;
        (ty, bs)
    };
    if r.overflow || bitsize > size * 8 + 64 {
        return None;
    }
    let data_end = (base + bitsize).min(end);
    let d = BitReader::at(buf, r.pos, data_end);
    let h = BitReader::at(buf, data_end, hend);
    let s = if ver >= Ver::R2007 { string_stream(buf, base, bitsize) } else { None };
    let mut rd = Rd { d, s, h, ver, cp: &sec.codepage, handle: map_handle };
    let (_, hv) = rd.d.h();
    if hv != 0 {
        rd.handle = hv;
    }
    // EED
    for _ in 0..10_000 {
        let n = rd.d.bs() as usize;
        if n == 0 || rd.d.overflow {
            break;
        }
        rd.d.h();
        rd.d.skip_bytes(n);
    }
    if rd.bad() {
        return None;
    }
    let name: &str = match ty {
        1 => "TEXT",
        2 => "ATTRIB",
        3 => "ATTDEF",
        4 => "BLOCK",
        5 => "ENDBLK",
        6 => "SEQEND",
        7 => "INSERT",
        8 => "MINSERT",
        10 => "VERTEX_2D",
        11 => "VERTEX_3D",
        12 => "VERTEX_MESH",
        13 => "VERTEX_PFACE",
        14 => "VERTEX_PFACE_FACE",
        15 => "POLYLINE_2D",
        16 => "POLYLINE_3D",
        17 => "ARC",
        18 => "CIRCLE",
        19 => "LINE",
        20..=26 => "DIMENSION",
        27 => "POINT",
        28 => "3DFACE",
        29 => "POLYLINE_PFACE",
        30 => "POLYLINE_MESH",
        31 => "SOLID",
        32 => "TRACE",
        33 => "SHAPE",
        34 => "VIEWPORT",
        35 => "ELLIPSE",
        36 => "SPLINE",
        37 => "REGION",
        38 => "3DSOLID",
        39 => "BODY",
        40 => "RAY",
        41 => "XLINE",
        43 => "OLEFRAME",
        44 => "MTEXT",
        45 => "LEADER",
        46 => "TOLERANCE",
        47 => "MLINE",
        49 => "*BLOCK_HEADER",
        51 => "*LAYER",
        53 => "*STYLE",
        57 => "*LTYPE",
        69 => "*DIMSTYLE",
        74 => "OLE2FRAME",
        77 => "LWPOLYLINE",
        78 => "HATCH",
        t if t >= 500 => match classes.get(&t) {
            Some((n, _)) => n.as_str(),
            None => return Some(Parsed::Other),
        },
        _ => return Some(Parsed::Other),
    };
    match name {
        "*LAYER" => return parse_layer(&mut rd).map(Parsed::Layer),
        "*LTYPE" => return parse_ltype(&mut rd).map(Parsed::Ltype),
        "*STYLE" => return parse_style(&mut rd).map(Parsed::Style),
        "*BLOCK_HEADER" => return parse_block_header(&mut rd).map(Parsed::Block),
        "*DIMSTYLE" => return table_entry(&mut rd).map(Parsed::DimStyle),
        _ => {}
    }
    let is_entity = matches!(
        name,
        "TEXT" | "ATTRIB" | "ATTDEF" | "BLOCK" | "ENDBLK" | "SEQEND" | "INSERT" | "MINSERT" | "VERTEX_2D" | "VERTEX_3D" | "VERTEX_MESH"
            | "VERTEX_PFACE" | "VERTEX_PFACE_FACE" | "POLYLINE_2D" | "POLYLINE_3D" | "ARC" | "CIRCLE" | "LINE" | "DIMENSION" | "POINT"
            | "3DFACE" | "POLYLINE_PFACE" | "POLYLINE_MESH" | "SOLID" | "TRACE" | "SHAPE" | "VIEWPORT" | "ELLIPSE" | "SPLINE" | "REGION"
            | "3DSOLID" | "BODY" | "RAY" | "XLINE" | "OLEFRAME" | "MTEXT" | "LEADER" | "TOLERANCE" | "MLINE" | "OLE2FRAME" | "LWPOLYLINE"
            | "HATCH" | "IMAGE" | "WIPEOUT" | "MULTILEADER" | "ARC_DIMENSION" | "ACAD_TABLE" | "LIGHT" | "SURFACE" | "PLANESURFACE"
            | "EXTRUDEDSURFACE" | "LOFTEDSURFACE" | "REVOLVEDSURFACE" | "SWEPTSURFACE" | "MESH" | "HELIX" | "UNDERLAY" | "PDFUNDERLAY"
            | "DWFUNDERLAY" | "DGNUNDERLAY" | "CAMERA" | "SECTIONOBJECT" | "POINTCLOUD" | "POINTCLOUDEX" | "GEOPOSITIONMARKER"
    );
    let class_entity = ty >= 500 && classes.get(&ty).map(|c| c.1).unwrap_or(false);
    if !is_entity && !class_entity {
        return Some(Parsed::Other);
    }
    let mut er = common_entity(&mut rd)?;
    let g = match parse_entity(&mut rd, name, ty, &mut er) {
        Some(g) => g,
        None => {
            if rd.bad() {
                return None;
            }
            return Some(Parsed::Other);
        }
    };
    if rd.bad() {
        return None;
    }
    if let Geom::Unsupported { name } = &g {
        if name == "VIEWPORT" {
            return Some(Parsed::Other);
        }
        let n = name.clone();
        er.e.g = g;
        let _ = n;
    } else {
        er.e.g = g;
    }
    er.e.c.handle = rd.handle;
    Some(Parsed::Ent(Box::new(er)))
}

fn common_entity(rd: &mut Rd) -> Option<EntRaw> {
    let ver = rd.ver;
    let d = &mut rd.d;
    if d.b() {
        let n = if ver >= Ver::R2010 { d.bll() } else { d.rl() as u64 };
        d.skip_bytes(n as usize);
    }
    let entmode = d.bb();
    let nreact = d.bl() as usize;
    let xdic_missing = if ver >= Ver::R2004 { d.b() } else { false };
    if ver >= Ver::R2013 {
        d.b();
    }
    let nolinks = if ver < Ver::R2004 { d.b() } else { true };
    let mut e = Entity::new(Geom::Unsupported { name: String::new() });
    let mut color_handle = false;
    if ver >= Ver::R2004 {
        let raw = d.bs();
        let idx = (raw & 0x1FF) as i32;
        e.c.aci = idx;
        if raw & 0x8000 != 0 {
            let rgb = d.bl();
            let (a, tc) = color_from_rgb(idx, rgb);
            e.c.aci = a;
            e.c.true_color = tc;
        }
        if raw & 0x2000 != 0 {
            d.bl();
        }
        color_handle = raw & 0x4000 != 0;
    } else {
        e.c.aci = d.bs() as i16 as i32;
    }
    e.c.lt_scale = d.bd();
    if !(e.c.lt_scale > 0.0) || !e.c.lt_scale.is_finite() {
        e.c.lt_scale = 1.0;
    }
    let lt_flags = d.bb();
    let ps_flags = d.bb();
    let mut mat_flags = 0;
    if ver >= Ver::R2007 {
        mat_flags = d.bb();
        d.rc();
    }
    let mut vs = [false; 3];
    if ver >= Ver::R2010 {
        vs = [d.b(), d.b(), d.b()];
    }
    e.c.invisible = d.bs() & 1 != 0;
    e.c.lineweight = lineweight(d.rc());
    if d.overflow {
        return None;
    }
    // tutamaç akışı
    let owner = if entmode == 0 { rd.href() } else { 0 };
    for _ in 0..nreact.min(10_000) {
        rd.href();
    }
    if !xdic_missing {
        rd.href();
    }
    if color_handle {
        rd.href();
    }
    if !nolinks {
        rd.href();
        rd.href();
    }
    let layer_h = rd.href();
    let lt_h = if lt_flags == 3 { rd.href() } else { 0 };
    if ver >= Ver::R2007 && mat_flags == 3 {
        rd.href();
    }
    if ps_flags == 3 {
        rd.href();
    }
    for v in vs {
        if v {
            rd.href();
        }
    }
    e.c.paper = entmode == 1;
    Some(EntRaw { e, entmode, owner, layer_h, lt_flags, lt_h, style_h: 0, block_h: 0, owned: vec![], role: Role::Normal })
}

fn owned_list(rd: &mut Rd, n: usize) -> Vec<u64> {
    let mut v = Vec::with_capacity(n.min(100_000));
    for _ in 0..n.min(1_000_000) {
        if rd.h.overflow {
            break;
        }
        v.push(rd.href());
    }
    v
}

fn parse_entity(rd: &mut Rd, name: &str, ty: u16, er: &mut EntRaw) -> Option<Geom> {
    let ver = rd.ver;
    Some(match name {
        "LINE" => {
            let d = &mut rd.d;
            let zz = d.b();
            let sx = d.rd();
            let ex = d.dd(sx);
            let sy = d.rd();
            let ey = d.dd(sy);
            let (sz, ez) = if zz {
                (0.0, 0.0)
            } else {
                let sz = d.rd();
                (sz, d.dd(sz))
            };
            er.e.c.thickness = d.bt();
            er.e.c.extrusion = d.be();
            Geom::Line { a: V3::new(sx, sy, sz), b: V3::new(ex, ey, ez) }
        }
        "CIRCLE" | "ARC" => {
            let d = &mut rd.d;
            let c = d.bd3();
            let r = d.bd();
            er.e.c.thickness = d.bt();
            er.e.c.extrusion = d.be();
            if name == "ARC" {
                let start = d.bd();
                let end = d.bd();
                Geom::Arc { c, r, start, end }
            } else {
                Geom::Circle { c, r }
            }
        }
        "POINT" => {
            let d = &mut rd.d;
            let p = d.bd3();
            er.e.c.thickness = d.bt();
            er.e.c.extrusion = d.be();
            d.bd();
            Geom::Point { p }
        }
        "ELLIPSE" => {
            let d = &mut rd.d;
            let c = d.bd3();
            let major = d.bd3();
            er.e.c.extrusion = d.bd3();
            let ratio = d.bd();
            let start = d.bd();
            let end = d.bd();
            Geom::Ellipse { c, major, ratio, start, end }
        }
        "RAY" | "XLINE" => {
            let base = rd.d.bd3();
            let dir = rd.d.bd3();
            Geom::XLine { base, dir, ray: name == "RAY" }
        }
        "SOLID" | "TRACE" => {
            let d = &mut rd.d;
            er.e.c.thickness = d.bt();
            let z = d.bd();
            let mut pts = [V3::ZERO; 4];
            for p in pts.iter_mut() {
                let v = d.rd2();
                *p = V3::new(v.x, v.y, z);
            }
            er.e.c.extrusion = d.be();
            Geom::Solid { pts, filled: true, invisible_edges: 0, trace: name == "TRACE" }
        }
        "3DFACE" => {
            let d = &mut rd.d;
            let noflags = d.b();
            let zz = d.b();
            let x = d.rd();
            let y = d.rd();
            let z = if zz { 0.0 } else { d.rd() };
            let c1 = V3::new(x, y, z);
            let c2 = d.dd3(c1);
            let c3 = d.dd3(c2);
            let c4 = d.dd3(c3);
            let inv = if noflags { 0 } else { d.bs() as i32 };
            Geom::Solid { pts: [c1, c2, c3, c4], filled: false, invisible_edges: inv, trace: false }
        }
        "TEXT" | "ATTRIB" | "ATTDEF" => {
            let td = parse_text(rd, er)?;
            if name == "TEXT" {
                er.style_h = rd.href();
                return Some(Geom::Text(td));
            }
            if ver >= Ver::R2010 {
                rd.d.rc();
            }
            if ver >= Ver::R2018 {
                let at = rd.d.rc();
                if at > 1 {
                    // çok satırlı öznitelik: gömülü MTEXT, şimdilik atlanır
                    er.role = Role::Ignore;
                    return Some(Geom::Unsupported { name: "ATTRIB".into() });
                }
            }
            let tag = rd.t();
            rd.d.bs();
            let fl = rd.d.rc();
            if name == "ATTDEF" {
                er.role = Role::Ignore;
                return Some(Geom::Unsupported { name: "ATTDEF".into() });
            }
            er.style_h = rd.href();
            let mut td = td;
            td.tag = Some(tag);
            if fl & 1 != 0 {
                er.e.c.invisible = true;
            }
            er.role = Role::Attrib;
            Geom::Text(td)
        }
        "MTEXT" => {
            let d = &mut rd.d;
            let insert = d.bd3();
            er.e.c.extrusion = d.bd3();
            let xdir = d.bd3();
            let width = d.bd();
            if ver >= Ver::R2007 {
                d.bd();
            }
            let height = d.bd();
            let attachment = d.bs() as i32;
            d.bs();
            d.bd();
            d.bd();
            let text = rd.t();
            let mut ls = 1.0;
            if !rd.bad() {
                rd.d.bs();
                ls = rd.d.bd();
            }
            er.style_h = rd.href();
            Geom::MText(MTextData {
                text,
                insert,
                height,
                width,
                rotation: xdir.y.atan2(xdir.x),
                attachment: attachment.clamp(1, 9),
                line_spacing: if ls > 0.0 { ls } else { 1.0 },
                style: "Standard".into(),
            })
        }
        "INSERT" | "MINSERT" | "ACAD_TABLE" => {
            let d = &mut rd.d;
            let insert = d.bd3();
            let (sx, sy, sz) = match d.bb() {
                3 => (1.0, 1.0, 1.0),
                1 => {
                    let y = d.dd(1.0);
                    let z = d.dd(1.0);
                    (1.0, y, z)
                }
                2 => {
                    let x = d.rd();
                    (x, x, x)
                }
                _ => {
                    let x = d.rd();
                    let y = d.dd(x);
                    let z = d.dd(x);
                    (x, y, z)
                }
            };
            let rotation = d.bd();
            er.e.c.extrusion = d.bd3();
            let has_attribs = d.b();
            let mut n_owned = 0;
            if ver >= Ver::R2004 && has_attribs {
                n_owned = d.bl() as usize;
            }
            let (mut cols, mut rows, mut cs, mut rs) = (1, 1, 0.0, 0.0);
            if name == "MINSERT" {
                cols = d.bs() as i32;
                rows = d.bs() as i32;
                cs = d.bd();
                rs = d.bd();
            }
            er.block_h = rd.href();
            if has_attribs {
                if ver >= Ver::R2004 {
                    er.owned = owned_list(rd, n_owned);
                } else {
                    rd.href();
                    rd.href();
                }
            }
            er.role = Role::Insert;
            Geom::Insert(InsertData {
                block: String::new(),
                insert,
                sx,
                sy,
                sz,
                rotation,
                cols: cols.max(1),
                rows: rows.max(1),
                col_spacing: cs,
                row_spacing: rs,
                attribs: vec![],
            })
        }
        "VERTEX_2D" => {
            let d = &mut rd.d;
            let flags = d.rc();
            let p = d.bd3();
            let sw = d.bd();
            let ew = if sw < 0.0 { sw } else { d.bd() };
            let (sw, ew) = (sw.abs(), ew.abs());
            let bulge = d.bd();
            er.role = Role::Vertex(VertexData { p, sw, ew, bulge, flags, face: None });
            Geom::Unsupported { name: "VERTEX".into() }
        }
        "VERTEX_3D" | "VERTEX_MESH" | "VERTEX_PFACE" => {
            let flags = rd.d.rc();
            let p = rd.d.bd3();
            er.role = Role::Vertex(VertexData { p, sw: 0.0, ew: 0.0, bulge: 0.0, flags, face: None });
            Geom::Unsupported { name: "VERTEX".into() }
        }
        "VERTEX_PFACE_FACE" => {
            let d = &mut rd.d;
            let f = [d.bs() as i16 as i32, d.bs() as i16 as i32, d.bs() as i16 as i32, d.bs() as i16 as i32];
            er.role = Role::Vertex(VertexData { p: V3::ZERO, sw: 0.0, ew: 0.0, bulge: 0.0, flags: 128, face: Some(f) });
            Geom::Unsupported { name: "VERTEX".into() }
        }
        "POLYLINE_2D" | "POLYLINE_3D" | "POLYLINE_PFACE" | "POLYLINE_MESH" => {
            let d = &mut rd.d;
            let mut p = PolyData::default();
            let kind;
            let mut flags: u16 = 0;
            match name {
                "POLYLINE_2D" => {
                    kind = PolyKind::P2d;
                    flags = d.bs();
                    d.bs();
                    let sw = d.bd();
                    let ew = d.bd();
                    if sw == ew {
                        p.const_width = sw;
                    }
                    er.e.c.thickness = d.bt();
                    p.elevation = d.bd();
                    er.e.c.extrusion = d.be();
                    p.closed = flags & 1 != 0;
                }
                "POLYLINE_3D" => {
                    kind = PolyKind::P3d;
                    let sf = d.rc();
                    let cf = d.rc();
                    flags = if sf & 0x0C != 0 { 4 } else { 0 };
                    p.closed = cf & 1 != 0;
                    p.is3d = true;
                }
                "POLYLINE_PFACE" => {
                    kind = PolyKind::Pface;
                    d.bs();
                    d.bs();
                    p.is3d = true;
                }
                _ => {
                    kind = PolyKind::Mesh;
                    flags = d.bs();
                    d.bs();
                    p.mesh_m = d.bs() as i32;
                    p.mesh_n = d.bs() as i32;
                    d.bs();
                    d.bs();
                    p.mesh_closed_m = flags & 1 != 0;
                    p.mesh_closed_n = flags & 32 != 0;
                    p.closed = flags & 1 != 0;
                    p.is3d = true;
                }
            }
            let mut n_owned = 0;
            if ver >= Ver::R2004 {
                n_owned = rd.d.bl() as usize;
                er.owned = owned_list(rd, n_owned);
            }
            let _ = n_owned;
            er.role = Role::Poly { kind, data: p, flags };
            Geom::Unsupported { name: "POLYLINE".into() }
        }
        "LWPOLYLINE" => {
            let d = &mut rd.d;
            let flag = d.bs();
            let mut p = PolyData { lw: true, ..Default::default() };
            if flag & 4 != 0 {
                p.const_width = d.bd();
            }
            if flag & 8 != 0 {
                p.elevation = d.bd();
            }
            if flag & 2 != 0 {
                er.e.c.thickness = d.bd();
            }
            if flag & 1 != 0 {
                er.e.c.extrusion = d.bd3();
            }
            let np = d.bl() as usize;
            let nb = if flag & 16 != 0 { d.bl() as usize } else { 0 };
            let nid = if ver >= Ver::R2010 && flag & 1024 != 0 { d.bl() as usize } else { 0 };
            let nw = if flag & 32 != 0 { d.bl() as usize } else { 0 };
            if np > d.remaining() / 2 || nb > np + 1 || nw > np + 1 || nid > np + 1 {
                d.overflow = true;
                return None;
            }
            let mut prev = V2::ZERO;
            for i in 0..np {
                let v = if i == 0 { d.rd2() } else { d.dd2(prev) };
                prev = v;
                p.verts.push(PVert { p: V3::new(v.x, v.y, p.elevation), ..Default::default() });
            }
            for i in 0..nb {
                let b = d.bd();
                if let Some(v) = p.verts.get_mut(i) {
                    v.bulge = b;
                }
            }
            for _ in 0..nid {
                d.bl();
            }
            for i in 0..nw {
                let (s, e) = (d.bd(), d.bd());
                if let Some(v) = p.verts.get_mut(i) {
                    v.sw = s;
                    v.ew = e;
                }
            }
            p.closed = flag & 512 != 0;
            Geom::Polyline(p)
        }
        "SPLINE" => {
            let d = &mut rd.d;
            let mut scenario = d.bl();
            if ver >= Ver::R2013 {
                let sf = d.bl();
                let kp = d.bl();
                if sf & 1 != 0 {
                    scenario = 2;
                }
                if kp == 15 {
                    scenario = 1;
                }
            }
            let mut s = SplineData { degree: d.bl() as i32, ..Default::default() };
            let (mut nk, mut nc, mut nf, mut weighted) = (0usize, 0usize, 0usize, false);
            if scenario == 2 {
                d.bd();
                d.bd3();
                d.bd3();
                nf = d.bl() as usize;
            } else if scenario == 1 {
                s.rational = d.b();
                s.closed = d.b();
                s.periodic = d.b();
                d.bd();
                d.bd();
                nk = d.bl() as usize;
                nc = d.bl() as usize;
                weighted = d.b();
            } else {
                d.overflow = true;
                return None;
            }
            if nk + nc + nf > d.remaining() / 2 {
                d.overflow = true;
                return None;
            }
            for _ in 0..nk {
                s.knots.push(d.bd());
            }
            for _ in 0..nc {
                s.ctrl.push(d.bd3());
                if weighted {
                    s.weights.push(d.bd());
                }
            }
            for _ in 0..nf {
                s.fit.push(d.bd3());
            }
            if weighted {
                s.rational = true;
            }
            Geom::Spline(s)
        }
        "DIMENSION" => parse_dimension(rd, ty, er)?,
        "ARC_DIMENSION" => parse_dimension(rd, 1000, er)?,
        "LEADER" => {
            let d = &mut rd.d;
            d.b();
            d.bs();
            let path = d.bs();
            let n = d.bl() as usize;
            if n > d.remaining() / 6 {
                d.overflow = true;
                return None;
            }
            let verts: Vec<V3> = (0..n).map(|_| d.bd3()).collect();
            Geom::Leader { verts, arrow: true, spline: path == 1 }
        }
        "HATCH" => Geom::Hatch(parse_hatch(rd, er)?),
        "IMAGE" | "WIPEOUT" => {
            let d = &mut rd.d;
            d.bl();
            let o = d.bd3();
            let u = d.bd3();
            let v = d.bd3();
            let sz = d.rd2();
            let uu = u.mul(sz.x);
            let vv = v.mul(sz.y);
            Geom::Image { boundary: vec![o, o.add(uu), o.add(uu).add(vv), o.add(vv), o], wipeout: name == "WIPEOUT" }
        }
        "BLOCK" | "ENDBLK" | "SEQEND" => {
            er.role = Role::Ignore;
            Geom::Unsupported { name: name.into() }
        }
        "VIEWPORT" => Geom::Unsupported { name: "VIEWPORT".into() },
        other => Geom::Unsupported { name: other.to_string() },
    })
}

fn parse_text(rd: &mut Rd, er: &mut EntRaw) -> Option<TextData> {
    let d = &mut rd.d;
    let df = d.rc();
    let elev = if df & 1 == 0 { d.rd() } else { 0.0 };
    let ins = d.rd2();
    let align = if df & 2 == 0 {
        let x = d.dd(ins.x);
        let y = d.dd(ins.y);
        Some(V3::new(x, y, elev))
    } else {
        None
    };
    er.e.c.extrusion = d.be();
    er.e.c.thickness = d.bt();
    let oblique = if df & 4 == 0 { d.rd() } else { 0.0 };
    let rotation = if df & 8 == 0 { d.rd() } else { 0.0 };
    let height = d.rd();
    let wf = if df & 0x10 == 0 { d.rd() } else { 1.0 };
    let text = rd.t();
    let d = &mut rd.d;
    let gen = if df & 0x20 == 0 { d.bs() } else { 0 };
    let ha = if df & 0x40 == 0 { d.bs() } else { 0 };
    let va = if df & 0x80 == 0 { d.bs() } else { 0 };
    Some(TextData {
        text: decode_cad_escapes(&text),
        insert: V3::new(ins.x, ins.y, elev),
        align_pt: if ha != 0 || va != 0 { align } else { None },
        height,
        rotation,
        width_factor: if wf > 0.0 { wf } else { 1.0 },
        oblique,
        style: "Standard".into(),
        halign: HAlign::from_i(ha as i64),
        valign: VAlign::from_i(va as i64),
        mirror_x: gen & 2 != 0,
        mirror_y: gen & 4 != 0,
        tag: None,
    })
}

fn parse_dimension(rd: &mut Rd, ty: u16, er: &mut EntRaw) -> Option<Geom> {
    let ver = rd.ver;
    if ver >= Ver::R2010 {
        rd.d.rc();
    }
    let d = &mut rd.d;
    er.e.c.extrusion = d.bd3();
    let tm = d.rd2();
    let elev = d.bd();
    let flags1 = d.rc();
    let text = rd.t();
    let d = &mut rd.d;
    d.bd();
    d.bd();
    d.bd3();
    d.bd();
    d.bs();
    d.bs();
    d.bd();
    let measurement = d.bd();
    if ver >= Ver::R2007 {
        d.b();
        d.b();
        d.b();
    }
    d.rd2();
    let mut dd = DimData {
        block: String::new(),
        dim_type: 0,
        def_pt: V3::ZERO,
        text_mid: V3::new(tm.x, tm.y, elev),
        p13: V3::ZERO,
        p14: V3::ZERO,
        p15: V3::ZERO,
        p16: V3::ZERO,
        measurement,
        text,
        rotation: 0.0,
        style: "Standard".into(),
    };
    match ty {
        20 => {
            dd.def_pt = d.bd3();
            dd.p13 = d.bd3();
            dd.p14 = d.bd3();
            let f2 = d.rc();
            dd.dim_type = 6 | if f2 & 1 != 0 { 64 } else { 0 };
        }
        21 | 22 => {
            dd.p13 = d.bd3();
            dd.p14 = d.bd3();
            dd.def_pt = d.bd3();
            d.bd();
            if ty == 21 {
                dd.rotation = d.bd();
                dd.dim_type = 0;
            } else {
                dd.dim_type = 1;
            }
        }
        23 => {
            dd.def_pt = d.bd3();
            dd.p13 = d.bd3();
            dd.p14 = d.bd3();
            dd.p15 = d.bd3();
            dd.dim_type = 5;
        }
        1000 => {
            // yay uzunluğu ölçüsü: blok görüntüsüyle çizilir
            dd.def_pt = d.bd3();
            dd.p13 = d.bd3();
            dd.p14 = d.bd3();
            dd.p15 = d.bd3();
            dd.dim_type = 5;
        }
        24 => {
            let p16 = d.rd2();
            dd.p16 = V3::new(p16.x, p16.y, elev);
            dd.p13 = d.bd3();
            dd.p14 = d.bd3();
            dd.p15 = d.bd3();
            dd.def_pt = d.bd3();
            dd.dim_type = 2;
        }
        _ => {
            dd.def_pt = d.bd3();
            dd.p15 = d.bd3();
            d.bd();
            dd.dim_type = if ty == 25 { 4 } else { 3 };
        }
    }
    dd.dim_type |= 32;
    if flags1 & 1 == 0 {
        dd.dim_type |= 128;
    }
    er.style_h = rd.href();
    er.block_h = rd.href();
    Some(Geom::Dimension(dd))
}

fn parse_hatch(rd: &mut Rd, er: &mut EntRaw) -> Option<HatchData> {
    let ver = rd.ver;
    let mut h = HatchData { scale: 1.0, ..Default::default() };
    if ver >= Ver::R2004 {
        let grad = rd.d.bl();
        rd.d.bl();
        rd.d.bd();
        rd.d.bd();
        rd.d.bl();
        rd.d.bd();
        let nc = rd.d.bl() as usize;
        if nc > 64 {
            rd.d.overflow = true;
            return None;
        }
        for _ in 0..nc {
            rd.d.bd();
            let (_, tc) = rd.cmc();
            if let Some(c) = tc {
                let col = 0xFF00_0000 | c;
                if h.grad1.is_none() {
                    h.grad1 = Some(col);
                } else if h.grad2.is_none() {
                    h.grad2 = Some(col);
                }
            }
        }
        let _gname = rd.t();
        h.gradient = grad != 0;
    }
    h.elevation = rd.d.bd();
    er.e.c.extrusion = rd.d.bd3();
    h.pattern = rd.t();
    let d = &mut rd.d;
    h.solid = d.b();
    d.b();
    let npaths = d.bl() as usize;
    if npaths > d.remaining() / 8 {
        d.overflow = true;
        return None;
    }
    for _ in 0..npaths {
        let flags = d.bl();
        let mut pts: Vec<V2> = vec![];
        if flags & 2 == 0 {
            let nseg = d.bl() as usize;
            if nseg > d.remaining() / 8 {
                d.overflow = true;
                return None;
            }
            for _ in 0..nseg {
                let et = d.rc();
                let mut ep: Vec<V2> = vec![];
                match et {
                    1 => {
                        ep.push(d.rd2());
                        ep.push(d.rd2());
                    }
                    2 => {
                        let c = d.rd2();
                        let r = d.bd();
                        let sa = d.bd();
                        let ea = d.bd();
                        let ccw = d.b();
                        if ccw {
                            ep.extend(arc_points(c, r, sa, ea, 0.0, true));
                        } else {
                            ep.extend(arc_points(c, r, -sa, -ea, 0.0, false));
                        }
                    }
                    3 => {
                        let c = d.rd2();
                        let m = d.rd2();
                        let ratio = d.bd();
                        let sa = d.bd();
                        let ea = d.bd();
                        let ccw = d.b();
                        if ccw {
                            ep.extend(ellipse_points(c, m, ratio, sa, ea, 0.0, true));
                        } else {
                            ep.extend(ellipse_points(c, m, ratio, -sa, -ea, 0.0, false));
                        }
                    }
                    4 => {
                        let degree = d.bl() as usize;
                        let rational = d.b();
                        d.b();
                        let nk = d.bl() as usize;
                        let nc = d.bl() as usize;
                        if nk + nc > d.remaining() / 2 {
                            d.overflow = true;
                            return None;
                        }
                        let knots: Vec<f64> = (0..nk).map(|_| d.bd()).collect();
                        let mut ctrl = vec![];
                        let mut w = vec![];
                        for _ in 0..nc {
                            ctrl.push(d.rd2());
                            if rational {
                                w.push(d.bd());
                            }
                        }
                        let mut fit = vec![];
                        if ver >= Ver::R2010 {
                            let nf = d.bl() as usize;
                            if nf > d.remaining() / 2 {
                                d.overflow = true;
                                return None;
                            }
                            if nf > 0 {
                                for _ in 0..nf {
                                    fit.push(d.rd2());
                                }
                                d.rd2();
                                d.rd2();
                            }
                        }
                        if ctrl.len() >= 2 {
                            ep.extend(nurbs_points(degree.max(1), &knots, &ctrl, if rational { &w } else { &[] }, 0.0));
                        } else if fit.len() >= 2 {
                            ep.extend(fit_points_curve(&fit, false));
                        }
                    }
                    _ => {
                        d.overflow = true;
                        return None;
                    }
                }
                if ep.is_empty() {
                    continue;
                }
                if !pts.is_empty() && pts.last().unwrap().dist(ep[0]) < 1e-9 {
                    pts.extend_from_slice(&ep[1..]);
                } else {
                    pts.extend(ep);
                }
            }
        } else {
            let has_bulge = d.b();
            d.b();
            let nv = d.bl() as usize;
            if nv > d.remaining() / 2 {
                d.overflow = true;
                return None;
            }
            let mut verts = vec![];
            let mut bulges = vec![];
            for _ in 0..nv {
                verts.push(d.rd2());
                bulges.push(if has_bulge { d.bd() } else { 0.0 });
            }
            if !verts.is_empty() {
                pts.push(verts[0]);
                for v in 0..verts.len() {
                    let next = verts[(v + 1) % verts.len()];
                    if v == verts.len() - 1 && next.dist(verts[v]) < 1e-12 {
                        break;
                    }
                    bulge_arc(verts[v], next, bulges[v], 0.0, &mut pts);
                }
            }
        }
        let nb = d.bl() as usize;
        if nb > 1_000_000 {
            d.overflow = true;
            return None;
        }
        if pts.len() >= 2 {
            h.loops.push(HatchLoop { pts, flags: flags as i32 });
        }
    }
    d.bs();
    d.bs();
    if !h.solid {
        h.angle = d.bd();
        h.scale = d.bd();
        d.b();
        let nl = d.bs() as usize;
        for _ in 0..nl {
            let angle = d.bd();
            let base = d.bd2();
            let offset = d.bd2();
            let nd = d.bs() as usize;
            let dashes: Vec<f64> = (0..nd).map(|_| d.bd()).collect();
            if d.overflow {
                break;
            }
            h.lines.push(PatternLine { angle, base, offset, dashes });
        }
    }
    Some(h)
}

// ------------------------------------------------------------ tablolar

fn obj_common(rd: &mut Rd) -> Option<()> {
    let n = rd.d.bl() as usize;
    let xm = if rd.ver >= Ver::R2004 { rd.d.b() } else { false };
    if rd.ver >= Ver::R2013 {
        rd.d.b();
    }
    rd.href();
    for _ in 0..n.min(10_000) {
        rd.href();
    }
    if !xm {
        rd.href();
    }
    if rd.bad() {
        None
    } else {
        Some(())
    }
}

fn table_entry(rd: &mut Rd) -> Option<String> {
    obj_common(rd)?;
    let name = rd.t();
    rd.d.b();
    if rd.ver < Ver::R2007 {
        rd.d.bs();
    }
    rd.d.b();
    rd.href(); // dış başvuru bloğu
    if rd.bad() {
        None
    } else {
        Some(name)
    }
}

fn parse_layer(rd: &mut Rd) -> Option<LayerRaw> {
    let name = table_entry(rd)?;
    let flags = rd.d.bs();
    let (aci, tc) = rd.cmc();
    if rd.bad() {
        return None;
    }
    rd.href(); // plotstyle
    if rd.ver >= Ver::R2007 {
        rd.href(); // material
    }
    let lt_h = rd.href();
    let mut l = Layer::new(&name);
    l.aci = aci.abs().clamp(1, 255);
    l.true_color = tc;
    l.on = aci >= 0 && flags & 2 == 0;
    l.frozen = flags & 1 != 0;
    l.locked = flags & 8 != 0;
    l.plot = flags & 16 != 0;
    let lw = ((flags & 0x03E0) >> 5) as u8;
    l.lineweight = lineweight(lw);
    l.handle = rd.handle;
    Some(LayerRaw { l, lt_h })
}

fn parse_ltype(rd: &mut Rd) -> Option<Linetype> {
    let name = table_entry(rd)?;
    let description = rd.t();
    let d = &mut rd.d;
    d.bd();
    d.rc();
    let n = d.rc() as usize;
    let mut pattern = vec![];
    for _ in 0..n {
        pattern.push(d.bd());
        d.bs();
        d.rd();
        d.rd();
        d.bd();
        d.bd();
        d.bs();
    }
    if d.overflow {
        pattern.clear();
    }
    Some(Linetype { name, description, pattern, handle: rd.handle })
}

fn parse_style(rd: &mut Rd) -> Option<TextStyle> {
    let name = table_entry(rd)?;
    let d = &mut rd.d;
    d.b();
    d.b();
    let height = d.bd();
    let wf = d.bd();
    let oblique = d.bd();
    d.rc();
    d.bd();
    let font = rd.t();
    let big_font = rd.t();
    Some(TextStyle { name, font, big_font, height, width_factor: if wf > 0.0 { wf } else { 1.0 }, oblique, handle: rd.handle })
}

fn parse_block_header(rd: &mut Rd) -> Option<BlockHdr> {
    let name = table_entry(rd)?;
    let ver = rd.ver;
    let d = &mut rd.d;
    let anon = d.b();
    let atts = d.b();
    let xref = d.b();
    let overlay = d.b();
    d.b();
    let mut n_owned = 0;
    if ver >= Ver::R2004 && !xref && !overlay {
        n_owned = d.bl() as usize;
    }
    let base = d.bd3();
    let mut flags = 0;
    if anon {
        flags |= 1;
    }
    if atts {
        flags |= 2;
    }
    if xref {
        flags |= 4;
    }
    if overlay {
        flags |= 8;
    }
    let mut owned = vec![];
    if ver >= Ver::R2004 && !rd.bad() {
        rd.href(); // BLOCK varlığı
        owned = owned_list(rd, n_owned);
    }
    Some(BlockHdr { name, base, flags, owned })
}

// ------------------------------------------------------------ belge kurulumu

fn assemble(mut st: Store, sec: &Sections) -> Document {
    let mut doc = Document {
        version: match sec.ver {
            Ver::R2000 => "AC1015",
            Ver::R2004 => "AC1018",
            Ver::R2007 => "AC1021",
            Ver::R2010 => "AC1024",
            Ver::R2013 => "AC1027",
            Ver::R2018 => "AC1032",
        }
        .into(),
        codepage: sec.codepage.clone(),
        source_format: "dwg".into(),
        ins_units: 0,
        ..Default::default()
    };
    doc.layers = Table::default();
    doc.linetypes = Table::default();
    doc.styles = Table::default();

    // çizgi tipleri, stiller
    let mut lts: Vec<_> = st.ltypes.iter().collect();
    lts.sort_by_key(|(h, _)| **h);
    for (_, l) in lts {
        if !l.name.is_empty() && !doc.linetypes.contains(&l.name) {
            doc.linetypes.insert(&l.name.clone(), l.clone());
        }
    }
    let mut sts: Vec<_> = st.styles.iter().collect();
    sts.sort_by_key(|(h, _)| **h);
    for (_, s) in sts {
        if !s.name.is_empty() && !doc.styles.contains(&s.name) {
            doc.styles.insert(&s.name.clone(), s.clone());
        }
    }
    st.layers.sort_by_key(|(h, _)| *h);
    let mut layer_names: HashMap<u64, String> = HashMap::new();
    for (h, lr) in &st.layers {
        let mut l = lr.l.clone();
        l.linetype = st.ltypes.get(&lr.lt_h).map(|t| t.name.clone()).unwrap_or_else(|| "Continuous".into());
        layer_names.insert(*h, l.name.clone());
        if !doc.layers.contains(&l.name) {
            doc.layers.insert(&l.name.clone(), l);
        }
    }
    doc.ensure_defaults();

    st.blocks.sort_by_key(|(h, _)| *h);
    let ms = st.blocks.iter().find(|(_, b)| b.name.eq_ignore_ascii_case("*Model_Space")).map(|(h, _)| *h).unwrap_or(u64::MAX - 1);
    let ps = st.blocks.iter().find(|(_, b)| b.name.eq_ignore_ascii_case("*Paper_Space")).map(|(h, _)| *h).unwrap_or(u64::MAX - 2);
    // DWG anonim blokları numarasız saklar (*D, *T, *U, *Paper_Space): benzersiz ad ver
    {
        let mut used: std::collections::HashSet<String> = std::collections::HashSet::new();
        for (h, b) in st.blocks.iter() {
            if *h == ms || *h == ps || b.flags & 1 == 0 {
                used.insert(b.name.to_ascii_uppercase());
            }
        }
        let mut counter: HashMap<String, usize> = HashMap::new();
        for (h, b) in st.blocks.iter_mut() {
            if *h == ms || *h == ps {
                continue;
            }
            let is_anon = b.flags & 1 != 0 || b.name.starts_with('*');
            if !is_anon {
                continue;
            }
            let key = b.name.to_ascii_uppercase();
            if b.flags & 1 != 0 || used.contains(&key) {
                let start = if key.starts_with("*PAPER_SPACE") { 0 } else { 1 };
                let n = counter.entry(key.clone()).or_insert(start);
                loop {
                    let cand = format!("{}{}", b.name, n);
                    *n += 1;
                    if used.insert(cand.to_ascii_uppercase()) {
                        b.name = cand;
                        break;
                    }
                }
            } else {
                used.insert(key);
            }
        }
    }
    let block_names: HashMap<u64, String> = st.blocks.iter().map(|(h, b)| (*h, b.name.clone())).collect();

    // sahiplere göre grupla
    st.order.sort_unstable();
    let mut children: HashMap<u64, Vec<u64>> = HashMap::new();
    for &h in &st.order {
        let e = &st.ents[&h];
        let key = match e.entmode {
            2 => ms,
            1 => ps,
            _ => e.owner,
        };
        children.entry(key).or_default().push(h);
    }
    let owned_of = |owner: u64, explicit: &[u64], children: &HashMap<u64, Vec<u64>>| -> Vec<u64> {
        if !explicit.is_empty() {
            explicit.to_vec()
        } else {
            children.get(&owner).cloned().unwrap_or_default()
        }
    };

    let mut unsupported: HashMap<String, usize> = std::mem::take(&mut st.unsupported);
    let mut ctx = Ctx { st: &mut st, layer_names: &layer_names, block_names: &block_names, styles_doc: &doc.styles, unsupported: &mut unsupported };

    let build_list = |ctx: &mut Ctx, list: &[u64]| -> Vec<Entity> {
        let mut out = vec![];
        for h in list {
            if let Some(e) = ctx.finish(*h, &children) {
                out.push(e);
            }
        }
        out
    };

    let blocks: Vec<(u64, String, V3, i32, Vec<u64>)> =
        ctx.st.blocks.iter().map(|(h, b)| (*h, b.name.clone(), b.base, b.flags, b.owned.clone())).collect();
    let mut model = vec![];
    let mut paper = vec![];
    let mut out_blocks = vec![];
    for (h, name, base, flags, owned) in blocks {
        let list = owned_of(h, &owned, &children);
        let ents = build_list(&mut ctx, &list);
        if h == ms {
            model = ents;
            let mut b = Block::new(&name);
            b.handle = h;
            out_blocks.push(b);
        } else if h == ps {
            paper = ents;
            let mut b = Block::new(&name);
            b.handle = h;
            out_blocks.push(b);
        } else {
            let mut b = Block::new(&name);
            b.base = base;
            b.flags = flags;
            b.entities = ents;
            b.handle = h;
            out_blocks.push(b);
        }
    }
    // sahibi bulunamayan model nesneleri (bazı dosyalarda)
    if model.is_empty() && !block_names.contains_key(&ms) {
        if let Some(list) = children.get(&ms).cloned() {
            model = build_list(&mut ctx, &list);
        }
    }
    for e in paper.iter_mut() {
        e.c.paper = true;
    }
    for b in out_blocks {
        if !b.name.is_empty() && !doc.blocks.contains(&b.name) {
            doc.blocks.insert(&b.name.clone(), b);
        }
    }
    doc.entities = model;
    doc.paper = paper;
    let failed = st.failed;
    if failed > 0 {
        doc.warnings.push(format!("{} DWG nesnesi okunamadı ve atlandı.", failed));
    }
    let mut un: Vec<_> = unsupported.into_iter().collect();
    un.sort();
    for (n, c) in un {
        doc.warnings.push(format!("{} × {}: bu nesne türü henüz çizilemiyor.", c, n));
    }
    doc.assign_ids();
    doc
}

struct Ctx<'a> {
    st: &'a mut Store,
    layer_names: &'a HashMap<u64, String>,
    block_names: &'a HashMap<u64, String>,
    styles_doc: &'a Table<TextStyle>,
    unsupported: &'a mut HashMap<String, usize>,
}

impl Ctx<'_> {
    fn apply_common(&self, raw: &EntRaw, e: &mut Entity) {
        if let Some(n) = self.layer_names.get(&raw.layer_h) {
            e.c.layer = n.clone();
        }
        e.c.linetype = match raw.lt_flags {
            0 => "ByLayer".into(),
            1 => "ByBlock".into(),
            2 => "Continuous".into(),
            _ => self.st.ltypes.get(&raw.lt_h).map(|l| l.name.clone()).unwrap_or_else(|| "ByLayer".into()),
        };
        if e.c.extrusion.len() == 0.0 || !e.c.extrusion.x.is_finite() {
            e.c.extrusion = V3::Z;
        }
    }

    fn style_name(&self, h: u64) -> String {
        self.st.styles.get(&h).map(|s| s.name.clone()).unwrap_or_else(|| "Standard".into())
    }

    fn fix_text(&self, t: &mut TextData, style_h: u64) {
        t.style = self.style_name(style_h);
        if t.width_factor == 1.0 {
            if let Some(st) = self.styles_doc.get(&t.style) {
                if st.width_factor != 1.0 {
                    t.width_factor = st.width_factor;
                }
            }
        }
    }

    fn finish(&mut self, h: u64, children: &HashMap<u64, Vec<u64>>) -> Option<Entity> {
        let raw = self.st.ents.get(&h)?;
        match &raw.role {
            Role::Ignore | Role::Vertex(_) | Role::Attrib => return None,
            _ => {}
        }
        let mut e = raw.e.clone();
        self.apply_common(raw, &mut e);
        match &raw.role {
            Role::Normal => {
                match &mut e.g {
                    Geom::Text(t) => self.fix_text(t, raw.style_h),
                    Geom::MText(m) => m.style = self.style_name(raw.style_h),
                    Geom::Dimension(d) => {
                        d.block = self.block_names.get(&raw.block_h).cloned().unwrap_or_default();
                        if let Some(n) = self.st.dimstyles.get(&raw.style_h) {
                            d.style = n.clone();
                        }
                    }
                    Geom::Unsupported { name } => {
                        *self.unsupported.entry(name.clone()).or_insert(0) += 1;
                    }
                    _ => {}
                }
            }
            Role::Insert => {
                let block = self.block_names.get(&raw.block_h).cloned().unwrap_or_default();
                let list = if raw.owned.is_empty() { children.get(&h).cloned().unwrap_or_default() } else { raw.owned.clone() };
                let mut attribs = vec![];
                for a in list {
                    if let Some(ar) = self.st.ents.get(&a) {
                        if let (Role::Attrib, Geom::Text(td)) = (&ar.role, &ar.e.g) {
                            let mut ae = ar.e.clone();
                            self.apply_common(ar, &mut ae);
                            let mut td = td.clone();
                            self.fix_text(&mut td, ar.style_h);
                            ae.g = Geom::Text(td);
                            attribs.push(ae);
                        }
                    }
                }
                if let Geom::Insert(ins) = &mut e.g {
                    ins.block = block;
                    ins.attribs = attribs;
                }
            }
            Role::Poly { kind, data, flags } => {
                let mut p = data.clone();
                let list = if raw.owned.is_empty() { children.get(&h).cloned().unwrap_or_default() } else { raw.owned.clone() };
                let spline_fit = flags & 4 != 0;
                for v in list {
                    let Some(vr) = self.st.ents.get(&v) else { continue };
                    let Role::Vertex(vd) = &vr.role else { continue };
                    if let Some(f) = vd.face {
                        p.faces.push(f);
                        continue;
                    }
                    if *kind == PolyKind::Pface && vd.flags & 128 != 0 && vd.flags & 64 == 0 {
                        continue;
                    }
                    if spline_fit && vd.flags & 16 != 0 {
                        continue;
                    }
                    let mut pt = vd.p;
                    if *kind == PolyKind::P2d {
                        pt.z = p.elevation;
                    }
                    p.verts.push(PVert { p: pt, bulge: vd.bulge, sw: vd.sw, ew: vd.ew });
                }
                e.g = Geom::Polyline(p);
            }
            _ => {}
        }
        Some(e)
    }
}
