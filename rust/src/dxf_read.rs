//! ASCII DXF okuyucu.

use crate::curves::*;
use crate::geom::*;
use crate::model::*;
use crate::text::*;

#[derive(Debug)]
pub struct DxfError(pub String);

impl std::fmt::Display for DxfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Tek bir nesnenin grup kodu/değer listesi
struct Tags {
    codes: Vec<i32>,
    vals: Vec<String>,
}

impl Tags {
    fn new() -> Tags {
        Tags { codes: vec![], vals: vec![] }
    }
    fn len(&self) -> usize {
        self.codes.len()
    }
    fn str(&self, code: i32) -> Option<&str> {
        self.codes.iter().position(|c| *c == code).map(|i| self.vals[i].as_str())
    }
    fn has(&self, code: i32) -> bool {
        self.codes.contains(&code)
    }
    fn f(&self, code: i32, def: f64) -> f64 {
        self.str(code).and_then(|s| s.trim().parse().ok()).unwrap_or(def)
    }
    fn i(&self, code: i32, def: i64) -> i64 {
        match self.str(code) {
            Some(s) => {
                let t = s.trim();
                t.parse::<i64>().ok().or_else(|| t.parse::<f64>().ok().map(|v| v as i64)).unwrap_or(def)
            }
            None => def,
        }
    }
    fn p3(&self, xc: i32, def: V3) -> V3 {
        if !self.has(xc) {
            return def;
        }
        V3::new(self.f(xc, 0.0), self.f(xc + 10, 0.0), self.f(xc + 20, 0.0))
    }
    fn fat(&self, i: usize) -> f64 {
        self.vals[i].trim().parse().unwrap_or(0.0)
    }
    fn iat(&self, i: usize) -> i64 {
        let t = self.vals[i].trim();
        t.parse::<i64>().ok().or_else(|| t.parse::<f64>().ok().map(|v| v as i64)).unwrap_or(0)
    }
    fn s(&self, code: i32) -> String {
        self.str(code).map(|s| s.trim().to_string()).unwrap_or_default()
    }
}

pub struct DxfReader {
    lines: Vec<String>,
    pos: usize,
    code: i32,
    val: String,
    pub doc: Document,
}

pub fn read_dxf(bytes: &[u8]) -> Result<Document, DxfError> {
    if bytes.len() > 22 && &bytes[0..18] == b"AutoCAD Binary DXF" {
        return Err(DxfError("İkili (binary) DXF henüz desteklenmiyor. Dosyayı ASCII DXF olarak kaydedin.".into()));
    }
    let probe_len = bytes.len().min(64 * 1024);
    let probe: String = bytes[..probe_len].iter().map(|b| *b as char).collect();
    let mut codepage = "ANSI_1252".to_string();
    if let Some(p) = probe.find("$DWGCODEPAGE") {
        let rest = &probe[p..];
        let mut it = rest.lines().skip(1);
        if let (Some(c), Some(v)) = (it.next(), it.next()) {
            if c.trim() == "3" {
                codepage = v.trim().to_string();
            }
        }
    }
    let text = decode_smart(bytes, &codepage);
    let lines: Vec<String> = text.lines().map(|l| l.trim_end_matches('\r').to_string()).collect();
    let mut r = DxfReader { lines, pos: 0, code: 0, val: String::new(), doc: Document::default() };
    r.doc.codepage = codepage;
    r.doc.source_format = "dxf".into();
    r.doc.version = String::new();
    r.parse();
    r.doc.ensure_defaults();
    r.doc.assign_ids();
    if r.doc.entities.is_empty() && r.doc.blocks.is_empty() && r.doc.layers.len() <= 1 {
        return Err(DxfError("Dosyada okunabilir DXF verisi bulunamadı.".into()));
    }
    Ok(r.doc)
}

impl DxfReader {
    fn next(&mut self) -> bool {
        loop {
            if self.pos + 1 >= self.lines.len() {
                return false;
            }
            let c = self.lines[self.pos].trim().parse::<i32>();
            match c {
                Ok(c) => {
                    self.code = c;
                    self.val = self.lines[self.pos + 1].clone();
                    self.pos += 2;
                    return true;
                }
                Err(_) => {
                    // bozuk satır: bir satır kayarak eşitle
                    self.pos += 1;
                }
            }
        }
    }

    fn push_back(&mut self) {
        self.pos -= 2;
    }

    fn vt(&self) -> &str {
        self.val.trim()
    }

    fn parse(&mut self) {
        while self.next() {
            if self.code == 0 && self.vt() == "SECTION" {
                if !self.next() {
                    break;
                }
                let name = self.vt().to_string();
                match name.as_str() {
                    "HEADER" => self.header(),
                    "TABLES" => self.tables(),
                    "BLOCKS" => self.blocks(),
                    "ENTITIES" => {
                        let mut list = vec![];
                        let mut paper = vec![];
                        self.entity_list(&mut list, Some(&mut paper), "ENDSEC");
                        self.doc.entities = list;
                        self.doc.paper = paper;
                    }
                    _ => self.skip_section(),
                }
            } else if self.code == 0 && self.vt() == "EOF" {
                break;
            }
        }
    }

    fn skip_section(&mut self) {
        while self.next() {
            if self.code == 0 && self.vt() == "ENDSEC" {
                return;
            }
        }
    }

    fn header(&mut self) {
        let mut var: Option<String> = None;
        let mut vals: Vec<(i32, String)> = vec![];
        loop {
            let more = self.next();
            let flush = !more || self.code == 0 || self.code == 9;
            if flush {
                if let Some(v) = var.take() {
                    let get = |c: i32| -> f64 { vals.iter().find(|x| x.0 == c).and_then(|x| x.1.trim().parse().ok()).unwrap_or(0.0) };
                    let gets = |c: i32| -> String { vals.iter().find(|x| x.0 == c).map(|x| x.1.trim().to_string()).unwrap_or_default() };
                    match v.as_str() {
                        "$ACADVER" => self.doc.version = gets(1),
                        "$INSUNITS" => self.doc.ins_units = get(70) as i32,
                        "$LTSCALE" => {
                            let s = get(40);
                            if s > 0.0 {
                                self.doc.lt_scale = s;
                            }
                        }
                        "$EXTMIN" => self.doc.ext_min = Some(V3::new(get(10), get(20), get(30))),
                        "$EXTMAX" => self.doc.ext_max = Some(V3::new(get(10), get(20), get(30))),
                        "$INSBASE" => self.doc.ins_base = V3::new(get(10), get(20), get(30)),
                        "$CLAYER" => {
                            let l = gets(8);
                            if !l.is_empty() {
                                self.doc.current_layer = l;
                            }
                        }
                        _ => {}
                    }
                }
                vals.clear();
            }
            if !more {
                return;
            }
            if self.code == 0 {
                if self.vt() == "ENDSEC" {
                    return;
                }
            } else if self.code == 9 {
                var = Some(self.vt().to_string());
            } else {
                vals.push((self.code, self.val.clone()));
            }
        }
    }

    fn read_tags(&mut self) -> Tags {
        let mut t = Tags::new();
        while self.next() {
            if self.code == 0 {
                self.push_back();
                break;
            }
            t.codes.push(self.code);
            t.vals.push(self.val.clone());
        }
        t
    }

    fn tables(&mut self) {
        while self.next() {
            if self.code != 0 {
                continue;
            }
            let v = self.vt().to_string();
            match v.as_str() {
                "ENDSEC" => return,
                "TABLE" | "ENDTAB" => continue,
                "LAYER" => {
                    let t = self.read_tags();
                    let name = t.s(2);
                    if name.is_empty() {
                        continue;
                    }
                    let mut l = Layer::new(&name);
                    let flags = t.i(70, 0);
                    l.frozen = flags & 1 != 0;
                    l.locked = flags & 4 != 0;
                    let c = t.i(62, 7) as i32;
                    l.on = c >= 0;
                    l.aci = if c == 0 { 7 } else { c.abs() };
                    if t.has(420) {
                        l.true_color = Some(t.i(420, 0) as u32);
                    }
                    let lt = t.s(6);
                    if !lt.is_empty() {
                        l.linetype = lt;
                    }
                    l.lineweight = t.i(370, -3) as i16;
                    if t.has(290) {
                        l.plot = t.i(290, 1) != 0;
                    }
                    self.doc.layers.insert(&name, l);
                }
                "LTYPE" => {
                    let t = self.read_tags();
                    let name = t.s(2);
                    if name.is_empty() {
                        continue;
                    }
                    let pattern = (0..t.len()).filter(|i| t.codes[*i] == 49).map(|i| t.fat(i)).collect();
                    self.doc.linetypes.insert(&name, Linetype { name: name.clone(), description: t.s(3), pattern, handle: 0 });
                }
                "STYLE" => {
                    let t = self.read_tags();
                    let name = t.s(2);
                    if name.is_empty() {
                        continue;
                    }
                    let mut wf = t.f(41, 1.0);
                    if wf <= 0.0 {
                        wf = 1.0;
                    }
                    self.doc.styles.insert(
                        &name,
                        TextStyle { name: name.clone(), font: t.s(3), big_font: t.s(4), height: t.f(40, 0.0), width_factor: wf, oblique: rad(t.f(50, 0.0)), handle: 0 },
                    );
                }
                _ => {}
            }
        }
    }

    fn blocks(&mut self) {
        while self.next() {
            if self.code != 0 {
                continue;
            }
            let v = self.vt().to_string();
            if v == "ENDSEC" {
                return;
            }
            if v == "BLOCK" {
                let t = self.read_tags();
                let name = t.s(2);
                let mut b = Block::new(&name);
                b.flags = t.i(70, 0) as i32;
                b.base = t.p3(10, V3::ZERO);
                let mut list = vec![];
                self.entity_list(&mut list, None, "ENDBLK");
                b.entities = list;
                if !name.is_empty() {
                    self.doc.blocks.insert(&name, b);
                }
            }
        }
    }

    fn entity_list(&mut self, target: &mut Vec<Entity>, mut paper: Option<&mut Vec<Entity>>, term: &str) {
        while self.next() {
            if self.code != 0 {
                continue;
            }
            let ty = self.vt().to_string();
            if ty == term {
                if term == "ENDBLK" {
                    self.read_tags();
                }
                return;
            }
            if ty == "ENDSEC" || ty == "EOF" {
                self.push_back();
                return;
            }
            if let Some(e) = self.entity(&ty) {
                match paper.as_deref_mut() {
                    Some(p) if e.c.paper => p.push(e),
                    _ => target.push(e),
                }
            }
        }
    }

    fn entity(&mut self, ty: &str) -> Option<Entity> {
        let t = self.read_tags();
        let g = match ty {
            "LINE" => Geom::Line { a: t.p3(10, V3::ZERO), b: t.p3(11, V3::ZERO) },
            "POINT" => Geom::Point { p: t.p3(10, V3::ZERO) },
            "CIRCLE" => Geom::Circle { c: t.p3(10, V3::ZERO), r: t.f(40, 0.0) },
            "ARC" => Geom::Arc { c: t.p3(10, V3::ZERO), r: t.f(40, 0.0), start: rad(t.f(50, 0.0)), end: rad(t.f(51, 0.0)) },
            "ELLIPSE" => Geom::Ellipse {
                c: t.p3(10, V3::ZERO),
                major: t.p3(11, V3::new(1.0, 0.0, 0.0)),
                ratio: t.f(40, 1.0),
                start: t.f(41, 0.0),
                end: t.f(42, TWO_PI),
            },
            "LWPOLYLINE" => Geom::Polyline(lwpolyline(&t)),
            "POLYLINE" => Geom::Polyline(self.polyline(&t)),
            "SPLINE" => Geom::Spline(spline(&t)),
            "SOLID" | "TRACE" => {
                let p2 = t.p3(12, V3::ZERO);
                Geom::Solid { pts: [t.p3(10, V3::ZERO), t.p3(11, V3::ZERO), p2, t.p3(13, p2)], filled: true, invisible_edges: 0, trace: ty == "TRACE" }
            }
            "3DFACE" => {
                let p2 = t.p3(12, V3::ZERO);
                Geom::Solid {
                    pts: [t.p3(10, V3::ZERO), t.p3(11, V3::ZERO), p2, t.p3(13, p2)],
                    filled: false,
                    invisible_edges: t.i(70, 0) as i32,
                    trace: false,
                }
            }
            "TEXT" => Geom::Text(self.text(&t, false)),
            "ATTDEF" => return None,
            "MTEXT" => Geom::MText(mtext(&t)),
            "INSERT" => Geom::Insert(self.insert(&t)),
            // tablo: kendi anonim bloğunun görüntüsüyle çizilir
            "ACAD_TABLE" if !t.s(2).is_empty() => Geom::Insert(InsertData {
                block: t.s(2),
                insert: t.p3(10, V3::ZERO),
                sx: 1.0,
                sy: 1.0,
                sz: 1.0,
                rotation: 0.0,
                cols: 1,
                rows: 1,
                col_spacing: 0.0,
                row_spacing: 0.0,
                attribs: vec![],
            }),
            "DIMENSION" | "ARC_DIMENSION" => Geom::Dimension(DimData {
                block: t.s(2),
                dim_type: t.i(70, 0) as i32,
                def_pt: t.p3(10, V3::ZERO),
                text_mid: t.p3(11, V3::ZERO),
                p13: t.p3(13, V3::ZERO),
                p14: t.p3(14, V3::ZERO),
                p15: t.p3(15, V3::ZERO),
                p16: t.p3(16, V3::ZERO),
                measurement: t.f(42, 0.0),
                text: t.str(1).unwrap_or("").to_string(),
                rotation: rad(t.f(50, 0.0)),
                style: t.s(3),
            }),
            "LEADER" => {
                let mut verts = vec![];
                let mut x: Option<f64> = None;
                let mut y = 0.0;
                for i in 0..t.len() {
                    match t.codes[i] {
                        10 => {
                            if let Some(px) = x {
                                verts.push(V3::new(px, y, 0.0));
                            }
                            x = Some(t.fat(i));
                        }
                        20 => y = t.fat(i),
                        30 => {
                            if let Some(px) = x.take() {
                                verts.push(V3::new(px, y, t.fat(i)));
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(px) = x {
                    verts.push(V3::new(px, y, 0.0));
                }
                Geom::Leader { verts, arrow: t.i(71, 1) != 0, spline: t.i(72, 0) == 1 }
            }
            "XLINE" | "RAY" => Geom::XLine { base: t.p3(10, V3::ZERO), dir: t.p3(11, V3::new(1.0, 0.0, 0.0)), ray: ty == "RAY" },
            "HATCH" => Geom::Hatch(hatch(&t)),
            "IMAGE" | "WIPEOUT" => {
                let o = t.p3(10, V3::ZERO);
                let u = t.p3(11, V3::ZERO);
                let v = t.p3(12, V3::ZERO);
                let (w, h) = (t.f(13, 1.0), t.f(23, 1.0));
                let uu = u.mul(w);
                let vv = v.mul(h);
                Geom::Image { boundary: vec![o, o.add(uu), o.add(uu).add(vv), o.add(vv), o], wipeout: ty == "WIPEOUT" }
            }
            "SEQEND" | "VERTEX" | "ATTRIB" => return None,
            other => Geom::Unsupported { name: other.to_string() },
        };
        let mut e = Entity::new(g);
        self.common(&mut e, &t);
        Some(e)
    }

    fn common(&mut self, e: &mut Entity, t: &Tags) {
        let layer = t.s(8);
        if !layer.is_empty() {
            e.c.layer = layer;
        }
        if t.has(62) {
            e.c.aci = t.i(62, 256) as i32;
        }
        if t.has(420) {
            e.c.true_color = Some(t.i(420, 0) as u32);
        }
        let lt = t.s(6);
        if !lt.is_empty() {
            e.c.linetype = lt;
        }
        e.c.lt_scale = t.f(48, 1.0);
        if e.c.lt_scale <= 0.0 {
            e.c.lt_scale = 1.0;
        }
        if t.has(370) {
            e.c.lineweight = t.i(370, -1) as i16;
        }
        e.c.invisible = t.i(60, 0) != 0;
        e.c.paper = t.i(67, 0) != 0;
        e.c.handle = u64::from_str_radix(&t.s(5), 16).unwrap_or(0);
        if t.has(210) {
            e.c.extrusion = t.p3(210, V3::Z);
            if e.c.extrusion.len() == 0.0 {
                e.c.extrusion = V3::Z;
            }
        }
        e.c.thickness = t.f(39, 0.0);
        let l = e.c.layer.clone();
        self.doc.layer_or_create(&l);
    }

    fn polyline(&mut self, t: &Tags) -> PolyData {
        let mut p = PolyData::default();
        let flags = t.i(70, 0);
        p.closed = flags & 1 != 0;
        p.is3d = flags & 8 != 0;
        let mesh = flags & 16 != 0;
        let face = flags & 64 != 0;
        p.elevation = t.f(30, 0.0);
        p.const_width = t.f(40, 0.0);
        let spline_fit = flags & 4 != 0;
        if mesh {
            p.mesh_m = t.i(71, 0) as i32;
            p.mesh_n = t.i(72, 0) as i32;
            p.mesh_closed_m = flags & 1 != 0;
            p.mesh_closed_n = flags & 32 != 0;
            p.is3d = true;
        }
        if face {
            p.is3d = true;
        }
        while self.next() {
            if self.code != 0 {
                continue;
            }
            let ty = self.vt().to_string();
            if ty == "VERTEX" {
                let vt = self.read_tags();
                let vf = vt.i(70, 0);
                if face && vf & 128 != 0 && vf & 64 == 0 {
                    p.faces.push([vt.i(71, 0) as i32, vt.i(72, 0) as i32, vt.i(73, 0) as i32, vt.i(74, 0) as i32]);
                    continue;
                }
                if spline_fit && vf & 16 != 0 {
                    continue;
                }
                let mut pt = vt.p3(10, V3::ZERO);
                if !p.is3d {
                    pt.z = p.elevation;
                }
                p.verts.push(PVert { p: pt, bulge: vt.f(42, 0.0), sw: vt.f(40, 0.0), ew: vt.f(41, 0.0) });
            } else if ty == "SEQEND" {
                self.read_tags();
                break;
            } else {
                self.push_back();
                break;
            }
        }
        p
    }

    fn text(&mut self, t: &Tags, attrib: bool) -> TextData {
        let mut d = TextData {
            text: decode_cad_escapes(t.str(1).unwrap_or("")),
            insert: t.p3(10, V3::ZERO),
            align_pt: if t.has(11) { Some(t.p3(11, V3::ZERO)) } else { None },
            height: t.f(40, 1.0),
            rotation: rad(t.f(50, 0.0)),
            width_factor: t.f(41, 1.0),
            oblique: rad(t.f(51, 0.0)),
            style: {
                let s = t.s(7);
                if s.is_empty() {
                    "Standard".into()
                } else {
                    s
                }
            },
            halign: HAlign::from_i(t.i(72, 0)),
            valign: VAlign::from_i(if attrib { t.i(74, 0) } else { t.i(73, 0) }),
            mirror_x: t.i(71, 0) & 2 != 0,
            mirror_y: t.i(71, 0) & 4 != 0,
            tag: None,
        };
        if attrib {
            d.tag = Some(t.s(2));
        }
        if d.width_factor == 1.0 {
            if let Some(st) = self.doc.styles.get(&d.style) {
                if st.width_factor != 1.0 {
                    d.width_factor = st.width_factor;
                }
            }
        }
        d
    }

    fn insert(&mut self, t: &Tags) -> InsertData {
        let mut d = InsertData {
            block: t.s(2),
            insert: t.p3(10, V3::ZERO),
            sx: t.f(41, 1.0),
            sy: t.f(42, 1.0),
            sz: t.f(43, 1.0),
            rotation: rad(t.f(50, 0.0)),
            cols: t.i(70, 1).max(1) as i32,
            rows: t.i(71, 1).max(1) as i32,
            col_spacing: t.f(44, 0.0),
            row_spacing: t.f(45, 0.0),
            attribs: vec![],
        };
        if t.i(66, 0) == 1 {
            while self.next() {
                if self.code != 0 {
                    continue;
                }
                let ty = self.vt().to_string();
                if ty == "ATTRIB" {
                    let at = self.read_tags();
                    let td = self.text(&at, true);
                    let invisible = at.i(70, 0) & 1 != 0;
                    let mut e = Entity::new(Geom::Text(td));
                    self.common(&mut e, &at);
                    if invisible {
                        e.c.invisible = true;
                    }
                    d.attribs.push(e);
                } else if ty == "SEQEND" {
                    self.read_tags();
                    break;
                } else {
                    self.push_back();
                    break;
                }
            }
        }
        d
    }
}

fn lwpolyline(t: &Tags) -> PolyData {
    let mut p = PolyData { lw: true, ..Default::default() };
    let flags = t.i(70, 0);
    p.closed = flags & 1 != 0;
    p.const_width = t.f(43, 0.0);
    p.elevation = t.f(38, 0.0);
    let mut cur: Option<PVert> = None;
    for i in 0..t.len() {
        match t.codes[i] {
            10 => {
                if let Some(v) = cur.take() {
                    p.verts.push(v);
                }
                cur = Some(PVert { p: V3::new(t.fat(i), 0.0, p.elevation), ..Default::default() });
            }
            20 => {
                if let Some(v) = cur.as_mut() {
                    v.p.y = t.fat(i);
                }
            }
            40 => {
                if let Some(v) = cur.as_mut() {
                    v.sw = t.fat(i);
                }
            }
            41 => {
                if let Some(v) = cur.as_mut() {
                    v.ew = t.fat(i);
                }
            }
            42 => {
                if let Some(v) = cur.as_mut() {
                    v.bulge = t.fat(i);
                }
            }
            _ => {}
        }
    }
    if let Some(v) = cur {
        p.verts.push(v);
    }
    p
}

fn spline(t: &Tags) -> SplineData {
    let flags = t.i(70, 0);
    let mut s = SplineData {
        degree: t.i(71, 3) as i32,
        closed: flags & 1 != 0,
        periodic: flags & 2 != 0,
        rational: flags & 4 != 0,
        ..Default::default()
    };
    let mut c: Option<V3> = None;
    let mut f: Option<V3> = None;
    for i in 0..t.len() {
        match t.codes[i] {
            40 => s.knots.push(t.fat(i)),
            41 => s.weights.push(t.fat(i)),
            10 => {
                if let Some(p) = c.take() {
                    s.ctrl.push(p);
                }
                c = Some(V3::new(t.fat(i), 0.0, 0.0));
            }
            20 => {
                if let Some(p) = c.as_mut() {
                    p.y = t.fat(i);
                }
            }
            30 => {
                if let Some(mut p) = c.take() {
                    p.z = t.fat(i);
                    s.ctrl.push(p);
                }
            }
            11 => {
                if let Some(p) = f.take() {
                    s.fit.push(p);
                }
                f = Some(V3::new(t.fat(i), 0.0, 0.0));
            }
            21 => {
                if let Some(p) = f.as_mut() {
                    p.y = t.fat(i);
                }
            }
            31 => {
                if let Some(mut p) = f.take() {
                    p.z = t.fat(i);
                    s.fit.push(p);
                }
            }
            _ => {}
        }
    }
    if let Some(p) = c {
        s.ctrl.push(p);
    }
    if let Some(p) = f {
        s.fit.push(p);
    }
    s
}

fn mtext(t: &Tags) -> MTextData {
    let mut text = String::new();
    for i in 0..t.len() {
        if t.codes[i] == 3 {
            text.push_str(&t.vals[i]);
        }
    }
    for i in 0..t.len() {
        if t.codes[i] == 1 {
            text.push_str(&t.vals[i]);
        }
    }
    let rotation = if t.has(11) {
        let d = t.p3(11, V3::new(1.0, 0.0, 0.0));
        d.y.atan2(d.x)
    } else {
        rad(t.f(50, 0.0))
    };
    MTextData {
        text,
        insert: t.p3(10, V3::ZERO),
        height: t.f(40, 1.0),
        width: t.f(41, 0.0),
        rotation,
        attachment: (t.i(71, 1) as i32).clamp(1, 9),
        line_spacing: t.f(44, 1.0),
        style: {
            let s = t.s(7);
            if s.is_empty() {
                "Standard".into()
            } else {
                s
            }
        },
    }
}

fn hatch(t: &Tags) -> HatchData {
    let mut h = HatchData { scale: 1.0, ..Default::default() };
    let n = t.len();
    let mut i = 0;
    while i < n && t.codes[i] != 91 {
        match t.codes[i] {
            2 => h.pattern = t.vals[i].trim().to_string(),
            70 => h.solid = t.iat(i) == 1,
            30 => h.elevation = t.fat(i),
            _ => {}
        }
        i += 1;
    }
    if i >= n {
        return h;
    }
    let loop_count = t.iat(i);
    i += 1;
    for _ in 0..loop_count {
        while i < n && t.codes[i] != 92 {
            i += 1;
        }
        if i >= n {
            break;
        }
        let flags = t.iat(i) as i32;
        i += 1;
        let mut pts: Vec<V2> = vec![];
        if flags & 2 != 0 {
            let mut has_bulge = false;
            while i < n && t.codes[i] != 93 {
                if t.codes[i] == 72 {
                    has_bulge = t.iat(i) != 0;
                }
                i += 1;
            }
            let mut count = 0;
            if i < n {
                count = t.iat(i);
                i += 1;
            }
            let mut verts = vec![];
            let mut bulges = vec![];
            for _ in 0..count {
                if i >= n {
                    break;
                }
                let (mut x, mut y, mut b) = (0.0, 0.0, 0.0);
                if t.codes[i] == 10 {
                    x = t.fat(i);
                    i += 1;
                }
                if i < n && t.codes[i] == 20 {
                    y = t.fat(i);
                    i += 1;
                }
                if has_bulge && i < n && t.codes[i] == 42 {
                    b = t.fat(i);
                    i += 1;
                }
                verts.push(V2::new(x, y));
                bulges.push(b);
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
        } else {
            let mut edges = 0;
            if i < n && t.codes[i] == 93 {
                edges = t.iat(i);
                i += 1;
            }
            for _ in 0..edges {
                while i < n && t.codes[i] != 72 {
                    i += 1;
                }
                if i >= n {
                    break;
                }
                let et = t.iat(i);
                i += 1;
                let mut ep = vec![];
                i = hatch_edge(t, i, et, &mut ep);
                if ep.is_empty() {
                    continue;
                }
                if !pts.is_empty() && pts.last().unwrap().dist(ep[0]) < 1e-9 {
                    pts.extend_from_slice(&ep[1..]);
                } else {
                    pts.extend(ep);
                }
            }
        }
        if pts.len() >= 2 {
            h.loops.push(HatchLoop { pts, flags });
        }
    }
    // desen
    let mut cur: Option<PatternLine> = None;
    while i < n {
        let c = t.codes[i];
        match c {
            52 => h.angle = rad(t.fat(i)),
            41 => h.scale = t.fat(i),
            53 => {
                if let Some(pl) = cur.take() {
                    h.lines.push(pl);
                }
                cur = Some(PatternLine { angle: rad(t.fat(i)), base: V2::ZERO, offset: V2::ZERO, dashes: vec![] });
            }
            43 => {
                if let Some(pl) = cur.as_mut() {
                    pl.base.x = t.fat(i)
                }
            }
            44 => {
                if let Some(pl) = cur.as_mut() {
                    pl.base.y = t.fat(i)
                }
            }
            45 => {
                if let Some(pl) = cur.as_mut() {
                    pl.offset.x = t.fat(i)
                }
            }
            46 => {
                if let Some(pl) = cur.as_mut() {
                    pl.offset.y = t.fat(i)
                }
            }
            49 => {
                if let Some(pl) = cur.as_mut() {
                    pl.dashes.push(t.fat(i))
                }
            }
            450 => h.gradient = t.iat(i) != 0,
            421 => {
                let col = 0xFF00_0000 | (t.iat(i) as u32 & 0xFF_FFFF);
                if h.grad1.is_none() {
                    h.grad1 = Some(col);
                } else if h.grad2.is_none() {
                    h.grad2 = Some(col);
                }
            }
            98 | 47 => {
                if let Some(pl) = cur.take() {
                    h.lines.push(pl);
                }
            }
            _ => {}
        }
        i += 1;
    }
    if let Some(pl) = cur.take() {
        h.lines.push(pl);
    }
    h
}

fn hatch_edge(t: &Tags, mut i: usize, ty: i64, out: &mut Vec<V2>) -> usize {
    let n = t.len();
    macro_rules! get {
        ($c:expr) => {{
            if i < n && t.codes[i] == $c {
                i += 1;
                t.fat(i - 1)
            } else {
                0.0
            }
        }};
    }
    match ty {
        1 => {
            let (x1, y1, x2, y2) = (get!(10), get!(20), get!(11), get!(21));
            out.push(V2::new(x1, y1));
            out.push(V2::new(x2, y2));
        }
        2 => {
            let (cx, cy, r, sa, ea) = (get!(10), get!(20), get!(40), get!(50), get!(51));
            let ccw = if i < n && t.codes[i] == 73 {
                i += 1;
                t.iat(i - 1) != 0
            } else {
                true
            };
            if ccw {
                out.extend(arc_points(V2::new(cx, cy), r, rad(sa), rad(ea), 0.0, true));
            } else {
                out.extend(arc_points(V2::new(cx, cy), r, rad(-sa), rad(-ea), 0.0, false));
            }
        }
        3 => {
            let (cx, cy, mx, my, ratio, sa, ea) = (get!(10), get!(20), get!(11), get!(21), get!(40), get!(50), get!(51));
            let ccw = if i < n && t.codes[i] == 73 {
                i += 1;
                t.iat(i - 1) != 0
            } else {
                true
            };
            if ccw {
                out.extend(ellipse_points(V2::new(cx, cy), V2::new(mx, my), ratio, rad(sa), rad(ea), 0.0, true));
            } else {
                out.extend(ellipse_points(V2::new(cx, cy), V2::new(mx, my), ratio, rad(-sa), rad(-ea), 0.0, false));
            }
        }
        4 => {
            let mut degree = 3;
            let mut rational = false;
            let (mut nk, mut nc) = (0, 0);
            if i < n && t.codes[i] == 94 {
                degree = t.iat(i) as usize;
                i += 1;
            }
            if i < n && t.codes[i] == 73 {
                rational = t.iat(i) != 0;
                i += 1;
            }
            if i < n && t.codes[i] == 74 {
                i += 1;
            }
            if i < n && t.codes[i] == 95 {
                nk = t.iat(i);
                i += 1;
            }
            if i < n && t.codes[i] == 96 {
                nc = t.iat(i);
                i += 1;
            }
            let mut knots = vec![];
            for _ in 0..nk {
                if i < n && t.codes[i] == 40 {
                    knots.push(t.fat(i));
                    i += 1;
                }
            }
            let mut ctrl = vec![];
            let mut w = vec![];
            for _ in 0..nc {
                let (x, y) = (get!(10), get!(20));
                ctrl.push(V2::new(x, y));
                if i < n && t.codes[i] == 42 {
                    w.push(t.fat(i));
                    i += 1;
                }
            }
            let mut fit = vec![];
            if i < n && t.codes[i] == 97 {
                let nf = t.iat(i);
                i += 1;
                for _ in 0..nf {
                    let (x, y) = (get!(11), get!(21));
                    fit.push(V2::new(x, y));
                }
            }
            while i < n && matches!(t.codes[i], 12 | 22 | 13 | 23) {
                i += 1;
            }
            if ctrl.len() >= 2 {
                out.extend(nurbs_points(degree, &knots, &ctrl, if rational { &w } else { &[] }, 0.0));
            } else if fit.len() >= 2 {
                out.extend(fit_points_curve(&fit, false));
            }
        }
        _ => {}
    }
    i
}
