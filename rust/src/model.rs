//! Formattan bağımsız CAD modeli. DXF ve DWG okuyucuları bu modeli üretir,
//! düzenleme komutları bu modeli değiştirir, yazıcılar bu modelden dosya üretir.

use crate::colors::*;
use crate::geom::*;
use std::collections::HashMap;

pub type Id = u64;

#[derive(Clone, Debug)]
pub struct Common {
    pub id: Id,
    pub handle: u64,
    pub layer: String,
    /// ACI: 256 KATMANA GÖRE, 0 BLOĞA GÖRE
    pub aci: i32,
    pub true_color: Option<u32>,
    pub linetype: String,
    pub lt_scale: f64,
    /// mm*100; -1 katmana göre, -2 bloğa göre, -3 varsayılan
    pub lineweight: i16,
    pub invisible: bool,
    pub paper: bool,
    pub extrusion: V3,
    pub thickness: f64,
}

impl Default for Common {
    fn default() -> Self {
        Common {
            id: 0,
            handle: 0,
            layer: "0".into(),
            aci: BY_LAYER,
            true_color: None,
            linetype: "ByLayer".into(),
            lt_scale: 1.0,
            lineweight: -1,
            invisible: false,
            paper: false,
            extrusion: V3::Z,
            thickness: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PVert {
    pub p: V3,
    pub bulge: f64,
    pub sw: f64,
    pub ew: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HAlign {
    Left = 0,
    Center = 1,
    Right = 2,
    Aligned = 3,
    Middle = 4,
    Fit = 5,
}

impl HAlign {
    pub fn from_i(v: i64) -> HAlign {
        match v {
            1 => HAlign::Center,
            2 => HAlign::Right,
            3 => HAlign::Aligned,
            4 => HAlign::Middle,
            5 => HAlign::Fit,
            _ => HAlign::Left,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VAlign {
    Baseline = 0,
    Bottom = 1,
    Middle = 2,
    Top = 3,
}

impl VAlign {
    pub fn from_i(v: i64) -> VAlign {
        match v {
            1 => VAlign::Bottom,
            2 => VAlign::Middle,
            3 => VAlign::Top,
            _ => VAlign::Baseline,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TextData {
    pub text: String,
    pub insert: V3,
    pub align_pt: Option<V3>,
    pub height: f64,
    /// radyan
    pub rotation: f64,
    pub width_factor: f64,
    pub oblique: f64,
    pub style: String,
    pub halign: HAlign,
    pub valign: VAlign,
    pub mirror_x: bool,
    pub mirror_y: bool,
    /// ATTRIB etiketi
    pub tag: Option<String>,
}

impl Default for TextData {
    fn default() -> Self {
        TextData {
            text: String::new(),
            insert: V3::ZERO,
            align_pt: None,
            height: 1.0,
            rotation: 0.0,
            width_factor: 1.0,
            oblique: 0.0,
            style: "Standard".into(),
            halign: HAlign::Left,
            valign: VAlign::Baseline,
            mirror_x: false,
            mirror_y: false,
            tag: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct MTextData {
    /// Ham MTEXT içeriği (biçim kodları dahil)
    pub text: String,
    pub insert: V3,
    pub height: f64,
    pub width: f64,
    pub rotation: f64,
    /// 1..9
    pub attachment: i32,
    pub line_spacing: f64,
    pub style: String,
}

impl Default for MTextData {
    fn default() -> Self {
        MTextData {
            text: String::new(),
            insert: V3::ZERO,
            height: 1.0,
            width: 0.0,
            rotation: 0.0,
            attachment: 1,
            line_spacing: 1.0,
            style: "Standard".into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct InsertData {
    pub block: String,
    pub insert: V3,
    pub sx: f64,
    pub sy: f64,
    pub sz: f64,
    pub rotation: f64,
    pub cols: i32,
    pub rows: i32,
    pub col_spacing: f64,
    pub row_spacing: f64,
    pub attribs: Vec<Entity>,
}

impl Default for InsertData {
    fn default() -> Self {
        InsertData {
            block: String::new(),
            insert: V3::ZERO,
            sx: 1.0,
            sy: 1.0,
            sz: 1.0,
            rotation: 0.0,
            cols: 1,
            rows: 1,
            col_spacing: 0.0,
            row_spacing: 0.0,
            attribs: vec![],
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DimData {
    pub block: String,
    pub dim_type: i32,
    pub def_pt: V3,
    pub text_mid: V3,
    pub p13: V3,
    pub p14: V3,
    pub p15: V3,
    pub p16: V3,
    pub measurement: f64,
    pub text: String,
    pub rotation: f64,
    pub style: String,
}

#[derive(Clone, Debug)]
pub struct HatchLoop {
    /// OCS noktaları (kapalı halka)
    pub pts: Vec<V2>,
    pub flags: i32,
}

#[derive(Clone, Debug)]
pub struct PatternLine {
    pub angle: f64,
    pub base: V2,
    pub offset: V2,
    pub dashes: Vec<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct HatchData {
    pub pattern: String,
    pub solid: bool,
    pub elevation: f64,
    pub loops: Vec<HatchLoop>,
    pub lines: Vec<PatternLine>,
    pub scale: f64,
    pub angle: f64,
    pub gradient: bool,
    pub grad1: Option<u32>,
    pub grad2: Option<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct PolyData {
    pub verts: Vec<PVert>,
    pub closed: bool,
    pub const_width: f64,
    pub elevation: f64,
    /// 3B polyline (WCS)
    pub is3d: bool,
    /// LWPOLYLINE olarak mı okundu/yazılacak
    pub lw: bool,
    pub mesh_m: i32,
    pub mesh_n: i32,
    pub mesh_closed_m: bool,
    pub mesh_closed_n: bool,
    /// polyface yüzleri (1 tabanlı, negatif gizli kenar)
    pub faces: Vec<[i32; 4]>,
}

#[derive(Clone, Debug, Default)]
pub struct SplineData {
    pub degree: i32,
    pub closed: bool,
    pub periodic: bool,
    pub rational: bool,
    pub knots: Vec<f64>,
    pub ctrl: Vec<V3>,
    pub weights: Vec<f64>,
    pub fit: Vec<V3>,
}

#[derive(Clone, Debug)]
pub enum Geom {
    Line { a: V3, b: V3 },
    Point { p: V3 },
    Circle { c: V3, r: f64 },
    Arc { c: V3, r: f64, start: f64, end: f64 },
    Ellipse { c: V3, major: V3, ratio: f64, start: f64, end: f64 },
    Polyline(PolyData),
    Spline(SplineData),
    /// SOLID/TRACE (dolu) veya 3DFACE (kenar)
    Solid { pts: [V3; 4], filled: bool, invisible_edges: i32, trace: bool },
    Text(TextData),
    MText(MTextData),
    Insert(InsertData),
    Dimension(DimData),
    Leader { verts: Vec<V3>, arrow: bool, spline: bool },
    XLine { base: V3, dir: V3, ray: bool },
    Hatch(HatchData),
    Image { boundary: Vec<V3>, wipeout: bool },
    Unsupported { name: String },
}

#[derive(Clone, Debug)]
pub struct Entity {
    pub c: Common,
    pub g: Geom,
}

impl Entity {
    pub fn new(g: Geom) -> Entity {
        Entity { c: Common::default(), g }
    }

    pub fn type_name(&self) -> &str {
        match &self.g {
            Geom::Line { .. } => "LINE",
            Geom::Point { .. } => "POINT",
            Geom::Circle { .. } => "CIRCLE",
            Geom::Arc { .. } => "ARC",
            Geom::Ellipse { .. } => "ELLIPSE",
            Geom::Polyline(p) => {
                if p.lw {
                    "LWPOLYLINE"
                } else {
                    "POLYLINE"
                }
            }
            Geom::Spline(_) => "SPLINE",
            Geom::Solid { filled, trace, .. } => {
                if !*filled {
                    "3DFACE"
                } else if *trace {
                    "TRACE"
                } else {
                    "SOLID"
                }
            }
            Geom::Text(t) => {
                if t.tag.is_some() {
                    "ATTRIB"
                } else {
                    "TEXT"
                }
            }
            Geom::MText(_) => "MTEXT",
            Geom::Insert(_) => "INSERT",
            Geom::Dimension(_) => "DIMENSION",
            Geom::Leader { .. } => "LEADER",
            Geom::XLine { ray, .. } => {
                if *ray {
                    "RAY"
                } else {
                    "XLINE"
                }
            }
            Geom::Hatch(_) => "HATCH",
            Geom::Image { wipeout, .. } => {
                if *wipeout {
                    "WIPEOUT"
                } else {
                    "IMAGE"
                }
            }
            Geom::Unsupported { name } => name,
        }
    }

    /// Kullanıcıya gösterilecek Türkçe ad
    pub fn display_name(&self) -> &'static str {
        match &self.g {
            Geom::Line { .. } => "Çizgi",
            Geom::Point { .. } => "Nokta",
            Geom::Circle { .. } => "Daire",
            Geom::Arc { .. } => "Yay",
            Geom::Ellipse { .. } => "Elips",
            Geom::Polyline(p) => {
                if p.mesh_m > 0 || !p.faces.is_empty() {
                    "Ağ (Mesh)"
                } else if p.is3d {
                    "3B Çoklu çizgi"
                } else {
                    "Çoklu çizgi"
                }
            }
            Geom::Spline(_) => "Spline",
            Geom::Solid { filled, .. } => {
                if *filled {
                    "Dolu alan"
                } else {
                    "3B Yüz"
                }
            }
            Geom::Text(t) => {
                if t.tag.is_some() {
                    "Öznitelik"
                } else {
                    "Metin"
                }
            }
            Geom::MText(_) => "Çok satırlı metin",
            Geom::Insert(_) => "Blok",
            Geom::Dimension(_) => "Ölçü",
            Geom::Leader { .. } => "Kılavuz çizgi",
            Geom::XLine { ray, .. } => {
                if *ray {
                    "Işın"
                } else {
                    "Sonsuz çizgi"
                }
            }
            Geom::Hatch(_) => "Tarama",
            Geom::Image { wipeout, .. } => {
                if *wipeout {
                    "Maske"
                } else {
                    "Görüntü"
                }
            }
            Geom::Unsupported { .. } => "Desteklenmeyen nesne",
        }
    }

    /// OCS kullanan nesneler
    pub fn uses_ocs(&self) -> bool {
        match &self.g {
            Geom::Circle { .. } | Geom::Arc { .. } | Geom::Text(_) | Geom::Insert(_) | Geom::Solid { filled: true, .. } | Geom::Hatch(_) | Geom::Point { .. } => true,
            Geom::Polyline(p) => !p.is3d,
            _ => false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub name: String,
    pub aci: i32,
    pub true_color: Option<u32>,
    pub linetype: String,
    pub lineweight: i16,
    pub on: bool,
    pub frozen: bool,
    pub locked: bool,
    pub plot: bool,
    pub handle: u64,
}

impl Layer {
    pub fn new(name: &str) -> Layer {
        Layer {
            name: name.into(),
            aci: 7,
            true_color: None,
            linetype: "Continuous".into(),
            lineweight: -3,
            on: true,
            frozen: false,
            locked: false,
            plot: true,
            handle: 0,
        }
    }
    pub fn argb(&self) -> u32 {
        match self.true_color {
            Some(c) => true_color_to_argb(c),
            None => aci_to_argb(self.aci),
        }
    }
    pub fn visible(&self) -> bool {
        self.on && !self.frozen
    }
}

#[derive(Clone, Debug)]
pub struct Linetype {
    pub name: String,
    pub description: String,
    pub pattern: Vec<f64>,
    pub handle: u64,
}

impl Linetype {
    pub fn total(&self) -> f64 {
        self.pattern.iter().map(|v| v.abs()).sum()
    }
    pub fn is_continuous(&self) -> bool {
        self.pattern.is_empty() || self.total() <= 0.0
    }
}

#[derive(Clone, Debug)]
pub struct TextStyle {
    pub name: String,
    pub font: String,
    pub big_font: String,
    pub height: f64,
    pub width_factor: f64,
    pub oblique: f64,
    pub handle: u64,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub name: String,
    pub base: V3,
    pub flags: i32,
    pub entities: Vec<Entity>,
    pub handle: u64,
}

impl Block {
    pub fn new(name: &str) -> Block {
        Block { name: name.into(), base: V3::ZERO, flags: 0, entities: vec![], handle: 0 }
    }
    pub fn is_xref(&self) -> bool {
        self.flags & 4 != 0
    }
    pub fn is_anonymous(&self) -> bool {
        self.flags & 1 != 0 || self.name.starts_with('*')
    }
    pub fn is_layout(&self) -> bool {
        let u = self.name.to_uppercase();
        u.starts_with("*MODEL_SPACE") || u.starts_with("*PAPER_SPACE")
    }
}

/// Ad -> kayıt sözlüğü (büyük/küçük harf duyarsız, ekleme sırası korunur)
#[derive(Clone, Debug)]
pub struct Table<T> {
    pub items: Vec<T>,
    index: HashMap<String, usize>,
}

impl<T> Default for Table<T> {
    fn default() -> Self {
        Table { items: vec![], index: HashMap::new() }
    }
}

impl<T> Table<T> {
    pub fn get(&self, name: &str) -> Option<&T> {
        self.index.get(&name.to_uppercase()).map(|i| &self.items[*i])
    }
    pub fn get_mut(&mut self, name: &str) -> Option<&mut T> {
        match self.index.get(&name.to_uppercase()) {
            Some(i) => Some(&mut self.items[*i]),
            None => None,
        }
    }
    pub fn position(&self, name: &str) -> Option<usize> {
        self.index.get(&name.to_uppercase()).copied()
    }
    pub fn contains(&self, name: &str) -> bool {
        self.index.contains_key(&name.to_uppercase())
    }
    /// Varsa değiştirir, yoksa ekler.
    pub fn insert(&mut self, name: &str, v: T) {
        let k = name.to_uppercase();
        if let Some(i) = self.index.get(&k) {
            self.items[*i] = v;
        } else {
            self.index.insert(k, self.items.len());
            self.items.push(v);
        }
    }
    pub fn remove(&mut self, name: &str) -> Option<T> {
        let k = name.to_uppercase();
        let i = self.index.remove(&k)?;
        let v = self.items.remove(i);
        for idx in self.index.values_mut() {
            if *idx > i {
                *idx -= 1;
            }
        }
        Some(v)
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.items.iter()
    }
}

#[derive(Clone, Debug)]
pub struct Document {
    pub version: String,
    pub codepage: String,
    pub ins_units: i32,
    pub lt_scale: f64,
    pub ext_min: Option<V3>,
    pub ext_max: Option<V3>,
    pub ins_base: V3,
    pub layers: Table<Layer>,
    pub linetypes: Table<Linetype>,
    pub styles: Table<TextStyle>,
    pub blocks: Table<Block>,
    pub entities: Vec<Entity>,
    pub paper: Vec<Entity>,
    pub warnings: Vec<String>,
    pub current_layer: String,
    pub next_id: Id,
    /// Okunan dosyanın biçimi
    pub source_format: String,
}

impl Default for Document {
    fn default() -> Self {
        let mut d = Document {
            version: "AC1015".into(),
            codepage: "ANSI_1252".into(),
            ins_units: 4,
            lt_scale: 1.0,
            ext_min: None,
            ext_max: None,
            ins_base: V3::ZERO,
            layers: Table::default(),
            linetypes: Table::default(),
            styles: Table::default(),
            blocks: Table::default(),
            entities: vec![],
            paper: vec![],
            warnings: vec![],
            current_layer: "0".into(),
            next_id: 1,
            source_format: "new".into(),
        };
        d.ensure_defaults();
        d
    }
}

impl Document {
    /// Boş bir çizim (yeni dosya)
    pub fn new_drawing() -> Document {
        let mut d = Document::default();
        for (name, desc, pat) in [
            ("DASHED", "Kesikli __ __ __", vec![12.7, -6.35]),
            ("CENTER", "Eksen ____ _ ____", vec![31.75, -6.35, 6.35, -6.35]),
            ("HIDDEN", "Gizli __ __ __", vec![6.35, -3.175]),
            ("DOT", "Noktalı . . . .", vec![0.0, -6.35]), // i18n: yok (dosyaya yazılan açıklama)
        ] {
            d.linetypes.insert(name, Linetype { name: name.into(), description: desc.into(), pattern: pat, handle: 0 });
        }
        d
    }

    pub fn ensure_defaults(&mut self) {
        if !self.layers.contains("0") {
            self.layers.insert("0", Layer::new("0"));
        }
        for n in ["ByBlock", "ByLayer", "Continuous"] {
            if !self.linetypes.contains(n) {
                self.linetypes.insert(n, Linetype { name: n.into(), description: String::new(), pattern: vec![], handle: 0 });
            }
        }
        if !self.styles.contains("Standard") {
            self.styles.insert(
                "Standard",
                TextStyle { name: "Standard".into(), font: "txt".into(), big_font: String::new(), height: 0.0, width_factor: 1.0, oblique: 0.0, handle: 0 },
            );
        }
    }

    pub fn layer_or_create(&mut self, name: &str) -> &mut Layer {
        if !self.layers.contains(name) {
            self.layers.insert(name, Layer::new(name));
        }
        self.layers.get_mut(name).unwrap()
    }

    pub fn layer_argb(&self, name: &str) -> u32 {
        self.layers.get(name).map(|l| l.argb()).unwrap_or(FOREGROUND)
    }

    pub fn alloc_id(&mut self) -> Id {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Okuma sonrası tüm nesnelere kimlik atar.
    pub fn assign_ids(&mut self) {
        let mut next = self.next_id;
        fn walk(list: &mut [Entity], next: &mut Id) {
            for e in list {
                if e.c.id == 0 {
                    e.c.id = *next;
                    *next += 1;
                }
                if let Geom::Insert(ins) = &mut e.g {
                    walk(&mut ins.attribs, next);
                }
            }
        }
        walk(&mut self.entities, &mut next);
        walk(&mut self.paper, &mut next);
        for b in self.blocks.items.iter_mut() {
            walk(&mut b.entities, &mut next);
        }
        self.next_id = next;
    }

    pub fn find(&self, id: Id) -> Option<usize> {
        self.entities.iter().position(|e| e.c.id == id)
    }

    pub fn entity(&self, id: Id) -> Option<&Entity> {
        self.entities.iter().find(|e| e.c.id == id)
    }

    pub fn entity_stats(&self) -> Vec<(String, usize)> {
        let mut m: HashMap<String, usize> = HashMap::new();
        for e in &self.entities {
            *m.entry(e.type_name().to_string()).or_default() += 1;
        }
        let mut v: Vec<_> = m.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v
    }

    pub fn version_name(&self) -> String {
        version_name(&self.version)
    }

    /// Benzersiz anonim blok adı (örn. *D12)
    pub fn unique_block_name(&self, prefix: &str) -> String {
        let mut i = 1;
        loop {
            let n = format!("{}{}", prefix, i);
            if !self.blocks.contains(&n) {
                return n;
            }
            i += 1;
        }
    }
}

pub fn version_name(v: &str) -> String {
    match v {
        "AC1006" => "R10",
        "AC1009" => "R11/R12",
        "AC1012" => "R13",
        "AC1014" => "R14",
        "AC1015" => "AutoCAD 2000",
        "AC1018" => "AutoCAD 2004",
        "AC1021" => "AutoCAD 2007",
        "AC1024" => "AutoCAD 2010",
        "AC1027" => "AutoCAD 2013",
        "AC1032" => "AutoCAD 2018",
        "" => "Bilinmiyor",
        other => return other.to_string(),
    }
    .to_string()
}

pub fn units_name(u: i32) -> &'static str {
    match u {
        0 => "Birimsiz",
        1 => "İnç",
        2 => "Fit",
        3 => "Mil",
        4 => "Milimetre",
        5 => "Santimetre",
        6 => "Metre",
        7 => "Kilometre",
        10 => "Yarda",
        14 => "Desimetre",
        _ => "Diğer",
    }
}
