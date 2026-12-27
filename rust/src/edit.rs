//! Düzenleme motoru: çizim verisini değiştiren komutlar, geri al / yinele,
//! seçim ve nesneye yapışma.

use crate::curves::*;
use crate::geom::*;
use crate::model::*;
use crate::scene::{entity_segments, estimate_extents};
use crate::text::plain_to_mtext;
use crate::transform::*;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct EditError(pub String);

impl std::fmt::Display for EditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<TransformError> for EditError {
    fn from(e: TransformError) -> Self {
        EditError(e.0)
    }
}

pub type EResult<T> = Result<T, EditError>;

#[derive(Clone, Debug)]
enum Change {
    Entity { index: usize, before: Option<Entity>, after: Option<Entity> },
    Block { name: String, before: Option<Block>, after: Option<Block> },
    Layer { name: String, before: Option<Layer>, after: Option<Layer> },
}

#[derive(Clone, Debug)]
struct Command {
    label: String,
    changes: Vec<Change>,
}

pub struct Engine {
    pub doc: Document,
    undo: Vec<Command>,
    redo: Vec<Command>,
    pub selection: Vec<Id>,
    pub dirty: bool,
    bbox_cache: HashMap<Id, BBox>,
    /// Değişiklik sayacı (sahne yeniden üretimi için)
    pub revision: u64,
}

const UNDO_LIMIT: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SnapKind {
    End,
    Mid,
    Center,
    Quadrant,
    Insert,
    Node,
    Intersection,
}

impl SnapKind {
    pub fn name(&self) -> &'static str {
        match self {
            SnapKind::End => "Uç nokta",
            SnapKind::Mid => "Orta nokta",
            SnapKind::Center => "Merkez",
            SnapKind::Quadrant => "Çeyrek",
            SnapKind::Insert => "Ekleme noktası",
            SnapKind::Node => "Nokta",
            SnapKind::Intersection => "Kesişim",
        }
    }
}

impl Engine {
    pub fn new(doc: Document) -> Engine {
        Engine { doc, undo: vec![], redo: vec![], selection: vec![], dirty: false, bbox_cache: HashMap::new(), revision: 0 }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.last().map(|c| c.label.as_str())
    }
    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|c| c.label.as_str())
    }

    fn tol(&self) -> f64 {
        let b = estimate_extents(&self.doc);
        if b.is_empty() {
            0.01
        } else {
            (b.diagonal() * 2e-5).max(1e-9)
        }
    }

    // ----------------------------------------------------- uygulama
    fn apply(&mut self, ch: &Change, forward: bool) {
        match ch {
            Change::Entity { index, before, after } => {
                let (from, to) = if forward { (before, after) } else { (after, before) };
                match (from, to) {
                    (None, Some(e)) => {
                        let i = (*index).min(self.doc.entities.len());
                        self.doc.entities.insert(i, e.clone());
                    }
                    (Some(old), None) => {
                        if let Some(i) = self.doc.find(old.c.id) {
                            self.doc.entities.remove(i);
                        }
                    }
                    (Some(old), Some(new)) => {
                        if let Some(i) = self.doc.find(old.c.id) {
                            self.doc.entities[i] = new.clone();
                        }
                    }
                    (None, None) => {}
                }
                if let Some(e) = before.as_ref().or(after.as_ref()) {
                    self.bbox_cache.remove(&e.c.id);
                }
            }
            Change::Block { name, before, after } => {
                let to = if forward { after } else { before };
                match to {
                    Some(b) => self.doc.blocks.insert(name, b.clone()),
                    None => {
                        self.doc.blocks.remove(name);
                    }
                }
                self.bbox_cache.clear();
            }
            Change::Layer { name, before, after } => {
                let to = if forward { after } else { before };
                match to {
                    Some(l) => self.doc.layers.insert(name, l.clone()),
                    None => {
                        self.doc.layers.remove(name);
                    }
                }
                self.bbox_cache.clear();
            }
        }
    }

    fn commit(&mut self, label: &str, changes: Vec<Change>) {
        if changes.is_empty() {
            return;
        }
        for ch in &changes {
            self.apply(ch, true);
        }
        self.undo.push(Command { label: label.into(), changes });
        if self.undo.len() > UNDO_LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.dirty = true;
        self.revision += 1;
    }

    pub fn undo(&mut self) -> EResult<String> {
        let cmd = self.undo.pop().ok_or_else(|| EditError("Geri alınacak işlem yok.".into()))?;
        for ch in cmd.changes.iter().rev() {
            self.apply(ch, false);
        }
        self.selection.retain(|id| self.doc.find(*id).is_some());
        let label = cmd.label.clone();
        self.redo.push(cmd);
        self.dirty = true;
        self.revision += 1;
        Ok(label)
    }

    pub fn redo(&mut self) -> EResult<String> {
        let cmd = self.redo.pop().ok_or_else(|| EditError("Yinelenecek işlem yok.".into()))?;
        for ch in &cmd.changes {
            self.apply(ch, true);
        }
        self.selection.retain(|id| self.doc.find(*id).is_some());
        let label = cmd.label.clone();
        self.undo.push(cmd);
        self.dirty = true;
        self.revision += 1;
        Ok(label)
    }

    // ----------------------------------------------------- oluşturma
    fn new_entity(&mut self, g: Geom) -> Entity {
        let mut e = Entity::new(g);
        e.c.id = self.doc.alloc_id();
        let cl = self.doc.current_layer.clone();
        self.doc.layer_or_create(&cl);
        e.c.layer = cl;
        e
    }

    fn check_current_layer(&self) -> EResult<()> {
        if let Some(l) = self.doc.layers.get(&self.doc.current_layer) {
            if l.locked {
                return Err(EditError(format!("Geçerli katman '{}' kilitli. Önce kilidini açın veya başka katman seçin.", l.name)));
            }
            if l.frozen {
                return Err(EditError(format!("Geçerli katman '{}' dondurulmuş.", l.name)));
            }
        }
        Ok(())
    }

    pub fn add(&mut self, label: &str, g: Geom) -> EResult<Id> {
        self.check_current_layer()?;
        let e = self.new_entity(g);
        let id = e.c.id;
        let index = self.doc.entities.len();
        self.commit(label, vec![Change::Entity { index, before: None, after: Some(e) }]);
        Ok(id)
    }

    pub fn add_line(&mut self, a: V2, b: V2) -> EResult<Id> {
        if a.dist(b) < 1e-12 {
            return Err(EditError("Çizginin uzunluğu sıfır olamaz.".into()));
        }
        self.add("Çizgi", Geom::Line { a: V3::from2(a, 0.0), b: V3::from2(b, 0.0) })
    }

    pub fn add_polyline(&mut self, pts: &[V2], closed: bool) -> EResult<Id> {
        if pts.len() < 2 {
            return Err(EditError("Çoklu çizgi için en az iki nokta gerekir.".into()));
        }
        let verts = pts.iter().map(|p| PVert { p: V3::from2(*p, 0.0), ..Default::default() }).collect();
        self.add("Çoklu çizgi", Geom::Polyline(PolyData { verts, closed, lw: true, ..Default::default() }))
    }

    pub fn add_rect(&mut self, a: V2, b: V2) -> EResult<Id> {
        if (a.x - b.x).abs() < 1e-12 || (a.y - b.y).abs() < 1e-12 {
            return Err(EditError("Dikdörtgenin genişliği ve yüksekliği sıfırdan büyük olmalı.".into()));
        }
        let pts = [a, V2::new(b.x, a.y), b, V2::new(a.x, b.y)];
        let verts = pts.iter().map(|p| PVert { p: V3::from2(*p, 0.0), ..Default::default() }).collect();
        self.add("Dikdörtgen", Geom::Polyline(PolyData { verts, closed: true, lw: true, ..Default::default() }))
    }

    pub fn add_circle(&mut self, c: V2, r: f64) -> EResult<Id> {
        if r <= 0.0 {
            return Err(EditError("Yarıçap sıfırdan büyük olmalı.".into()));
        }
        self.add("Daire", Geom::Circle { c: V3::from2(c, 0.0), r })
    }

    /// Üç noktadan yay (başlangıç, ara, bitiş)
    pub fn add_arc_3p(&mut self, a: V2, m: V2, b: V2) -> EResult<Id> {
        let (c, r) = circle_from_3(a, m, b).ok_or_else(|| EditError("Üç nokta aynı doğru üzerinde; yay çizilemez.".into()))?;
        let (sa, ma, ea) = (a.sub(c).angle(), m.sub(c).angle(), b.sub(c).angle());
        // Ara noktayı içeren yönü seç
        let ccw_contains = normalize_angle(ma - sa) < normalize_angle(ea - sa);
        let (start, end) = if ccw_contains { (sa, ea) } else { (ea, sa) };
        self.add("Yay", Geom::Arc { c: V3::from2(c, 0.0), r, start: normalize_angle(start), end: normalize_angle(end) })
    }

    pub fn add_text(&mut self, p: V2, h: f64, rotation: f64, text: &str) -> EResult<Id> {
        if text.trim().is_empty() {
            return Err(EditError("Metin boş olamaz.".into()));
        }
        if h <= 0.0 {
            return Err(EditError("Metin yüksekliği sıfırdan büyük olmalı.".into()));
        }
        if text.contains('\n') {
            return self.add(
                "Metin",
                Geom::MText(MTextData { text: plain_to_mtext(text), insert: V3::from2(p, 0.0), height: h, rotation, attachment: 7, ..Default::default() }),
            );
        }
        self.add("Metin", Geom::Text(TextData { text: text.into(), insert: V3::from2(p, 0.0), height: h, rotation, ..Default::default() }))
    }

    pub fn add_point(&mut self, p: V2) -> EResult<Id> {
        self.add("Nokta", Geom::Point { p: V3::from2(p, 0.0) })
    }

    /// Hizalı ölçü: p1-p2 arası, p3 ölçü çizgisinin geçtiği nokta.
    pub fn add_aligned_dimension(&mut self, p1: V2, p2: V2, p3: V2, text_h: f64, precision: usize) -> EResult<Id> {
        self.check_current_layer()?;
        let len = p1.dist(p2);
        if len < 1e-12 {
            return Err(EditError("Ölçü noktaları aynı olamaz.".into()));
        }
        let th = if text_h > 0.0 { text_h } else { len * 0.05 };
        let d = p2.sub(p1).norm();
        let n = d.perp();
        let off = p3.sub(p1).dot(n);
        let sign = if off >= 0.0 { 1.0 } else { -1.0 };
        let a = p1.add(n.mul(off));
        let b = p2.add(n.mul(off));
        let gap = th * 0.25;
        let ext = th * 0.5;
        let arrow = th;
        let block_name = self.doc.unique_block_name("*D");
        let mut blk = Block::new(&block_name);
        blk.flags = 1;
        let mk = |g: Geom| -> Entity {
            let mut e = Entity::new(g);
            e.c.aci = crate::colors::BY_BLOCK;
            e.c.linetype = "ByBlock".into();
            e
        };
        // uzatma çizgileri
        if off.abs() > gap {
            blk.entities.push(mk(Geom::Line { a: V3::from2(p1.add(n.mul(sign * gap)), 0.0), b: V3::from2(a.add(n.mul(sign * ext)), 0.0) }));
            blk.entities.push(mk(Geom::Line { a: V3::from2(p2.add(n.mul(sign * gap)), 0.0), b: V3::from2(b.add(n.mul(sign * ext)), 0.0) }));
        }
        // ölçü çizgisi ve oklar
        blk.entities.push(mk(Geom::Line { a: V3::from2(a, 0.0), b: V3::from2(b, 0.0) }));
        let inside = len > arrow * 2.5;
        for (tip, dir) in [(a, if inside { d } else { d.mul(-1.0) }), (b, if inside { d.mul(-1.0) } else { d })] {
            let base = tip.add(dir.mul(arrow));
            let w = n.mul(arrow / 6.0);
            let p = [V3::from2(tip, 0.0), V3::from2(base.add(w), 0.0), V3::from2(base.sub(w), 0.0), V3::from2(base.sub(w), 0.0)];
            blk.entities.push(mk(Geom::Solid { pts: p, filled: true, invisible_edges: 0, trace: false }));
        }
        // metin
        let mut ang = d.angle();
        if ang > std::f64::consts::FRAC_PI_2 + 1e-9 || ang <= -std::f64::consts::FRAC_PI_2 + 1e-9 {
            ang += std::f64::consts::PI;
        }
        let up = V2::polar(ang, 1.0).perp();
        let mid = a.add(b).mul(0.5);
        let tpos = mid.add(up.mul(th * 0.3));
        let txt = format!("{:.*}", precision, len);
        blk.entities.push(mk(Geom::MText(MTextData { text: txt.clone(), insert: V3::from2(tpos, 0.0), height: th, rotation: normalize_angle(ang), attachment: 8, ..Default::default() })));
        let mut next = self.doc.next_id;
        for e in blk.entities.iter_mut() {
            e.c.id = next;
            next += 1;
        }
        self.doc.next_id = next;
        let dim = DimData {
            block: block_name.clone(),
            dim_type: 1 | 32,
            def_pt: V3::from2(b, 0.0),
            text_mid: V3::from2(tpos, 0.0),
            p13: V3::from2(p1, 0.0),
            p14: V3::from2(p2, 0.0),
            measurement: len,
            rotation: 0.0,
            ..Default::default()
        };
        let e = self.new_entity(Geom::Dimension(dim));
        let id = e.c.id;
        let index = self.doc.entities.len();
        self.commit("Ölçü", vec![Change::Block { name: block_name, before: None, after: Some(blk) }, Change::Entity { index, before: None, after: Some(e) }]);
        Ok(id)
    }

    // ------------------------------------------------------ değiştirme
    fn editable(&self, e: &Entity) -> EResult<()> {
        if let Some(l) = self.doc.layers.get(&e.c.layer) {
            if l.locked {
                return Err(EditError(format!("'{}' katmanı kilitli.", l.name)));
            }
        }
        Ok(())
    }

    fn collect(&self, ids: &[Id]) -> EResult<Vec<(usize, Entity)>> {
        if ids.is_empty() {
            return Err(EditError("Önce nesne seçin.".into()));
        }
        let set: HashSet<Id> = ids.iter().copied().collect();
        let mut v = vec![];
        for (i, e) in self.doc.entities.iter().enumerate() {
            if set.contains(&e.c.id) {
                self.editable(e)?;
                v.push((i, e.clone()));
            }
        }
        if v.is_empty() {
            return Err(EditError("Seçili nesneler bulunamadı.".into()));
        }
        Ok(v)
    }

    pub fn delete(&mut self, ids: &[Id]) -> EResult<usize> {
        let items = self.collect(ids)?;
        let n = items.len();
        // Silmeler büyük indisten küçüğe uygulanır; geri alma tersine ekler.
        let mut changes: Vec<Change> = items.into_iter().rev().map(|(i, e)| Change::Entity { index: i, before: Some(e), after: None }).collect();
        // Ölçü blokları da silinir
        let mut extra = vec![];
        for ch in &changes {
            if let Change::Entity { before: Some(e), .. } = ch {
                if let Geom::Dimension(d) = &e.g {
                    if let Some(b) = self.doc.blocks.get(&d.block) {
                        if b.is_anonymous() {
                            extra.push(Change::Block { name: d.block.clone(), before: Some(b.clone()), after: None });
                        }
                    }
                }
            }
        }
        changes.extend(extra);
        self.commit(&format!("Sil ({})", n), changes);
        self.selection.retain(|id| !ids.contains(id));
        Ok(n)
    }

    fn transform_changes(&mut self, items: Vec<(usize, Entity)>, m: &M2, copy: bool) -> EResult<(Vec<Change>, Vec<Id>)> {
        let mut changes = vec![];
        let mut new_ids = vec![];
        let mut append_at = self.doc.entities.len();
        for (i, e) in items {
            let mut ne = e.clone();
            if copy {
                ne.c.id = self.doc.alloc_id();
                if let Geom::Insert(ins) = &mut ne.g {
                    for a in ins.attribs.iter_mut() {
                        a.c.id = self.doc.next_id;
                        self.doc.next_id += 1;
                    }
                }
            }
            transform_entity(&mut ne, m)?;
            // Ölçü bloğu
            if let Geom::Dimension(d) = &mut ne.g {
                if let Some(b) = self.doc.blocks.get(&d.block).cloned() {
                    let mut nb = b.clone();
                    transform_block_entities(&mut nb.entities, m)?;
                    if copy {
                        let name = self.doc.unique_block_name("*D");
                        // aynı komutta birden fazla kopya için ad çakışmasını önle
                        let name = unique_against(&name, &changes);
                        nb.name = name.clone();
                        for be in nb.entities.iter_mut() {
                            be.c.id = self.doc.alloc_id();
                        }
                        d.block = name.clone();
                        changes.push(Change::Block { name, before: None, after: Some(nb) });
                    } else {
                        changes.push(Change::Block { name: b.name.clone(), before: Some(b), after: Some(nb) });
                    }
                }
            }
            if copy {
                new_ids.push(ne.c.id);
                changes.push(Change::Entity { index: append_at, before: None, after: Some(ne) });
                append_at += 1;
            } else {
                changes.push(Change::Entity { index: i, before: Some(e), after: Some(ne) });
            }
        }
        Ok((changes, new_ids))
    }

    pub fn move_by(&mut self, ids: &[Id], d: V2) -> EResult<()> {
        let items = self.collect(ids)?;
        let (ch, _) = self.transform_changes(items, &M2::translate(d.x, d.y), false)?;
        self.commit("Taşı", ch);
        Ok(())
    }

    pub fn copy_by(&mut self, ids: &[Id], d: V2) -> EResult<Vec<Id>> {
        let items = self.collect(ids)?;
        let (ch, new_ids) = self.transform_changes(items, &M2::translate(d.x, d.y), true)?;
        self.commit("Kopyala", ch);
        self.selection = new_ids.clone();
        Ok(new_ids)
    }

    pub fn rotate(&mut self, ids: &[Id], base: V2, angle: f64) -> EResult<()> {
        let items = self.collect(ids)?;
        let (ch, _) = self.transform_changes(items, &M2::rotate_about(base, angle), false)?;
        self.commit("Döndür", ch);
        Ok(())
    }

    pub fn scale(&mut self, ids: &[Id], base: V2, factor: f64) -> EResult<()> {
        if factor <= 0.0 || !factor.is_finite() {
            return Err(EditError("Ölçek çarpanı sıfırdan büyük olmalı.".into()));
        }
        let items = self.collect(ids)?;
        let (ch, _) = self.transform_changes(items, &M2::scale_about(base, factor), false)?;
        self.commit("Ölçekle", ch);
        Ok(())
    }

    pub fn mirror(&mut self, ids: &[Id], p1: V2, p2: V2, keep_original: bool) -> EResult<Vec<Id>> {
        if p1.dist(p2) < 1e-12 {
            return Err(EditError("Ayna çizgisi için iki farklı nokta gerekir.".into()));
        }
        let items = self.collect(ids)?;
        let (ch, new_ids) = self.transform_changes(items, &M2::mirror(p1, p2), keep_original)?;
        self.commit("Aynala", ch);
        if keep_original {
            self.selection = new_ids.clone();
        }
        Ok(new_ids)
    }

    /// Bir nesneyi verilen yeni hâliyle değiştirir (özellik düzenleme).
    pub fn replace(&mut self, label: &str, new: Entity) -> EResult<()> {
        let i = self.doc.find(new.c.id).ok_or_else(|| EditError("Nesne bulunamadı.".into()))?;
        let old = self.doc.entities[i].clone();
        self.editable(&old)?;
        // Katman değişiyorsa yeni katman da kilitli olmamalı
        if old.c.layer != new.c.layer {
            if let Some(l) = self.doc.layers.get(&new.c.layer) {
                if l.locked {
                    return Err(EditError(format!("'{}' katmanı kilitli.", l.name)));
                }
            }
        }
        let mut changes = vec![];
        if !self.doc.layers.contains(&new.c.layer) {
            changes.push(Change::Layer { name: new.c.layer.clone(), before: None, after: Some(Layer::new(&new.c.layer)) });
        }
        changes.push(Change::Entity { index: i, before: Some(old), after: Some(new) });
        self.commit(label, changes);
        Ok(())
    }

    // -------------------------------------------------------- katmanlar
    pub fn set_layer_flags(&mut self, name: &str, on: Option<bool>, locked: Option<bool>, frozen: Option<bool>) -> EResult<()> {
        let l = self.doc.layers.get(name).cloned().ok_or_else(|| EditError(format!("Katman bulunamadı: {}", name)))?;
        let mut nl = l.clone();
        if let Some(v) = on {
            nl.on = v;
        }
        if let Some(v) = locked {
            nl.locked = v;
        }
        if let Some(v) = frozen {
            if v && name.eq_ignore_ascii_case(&self.doc.current_layer) {
                return Err(EditError("Geçerli katman dondurulamaz.".into()));
            }
            nl.frozen = v;
        }
        // Görünürlük/kilit bir görünüm ayarıdır ama dosyaya kaydedilir; geri alma geçmişine yazılmaz.
        self.doc.layers.insert(name, nl);
        self.dirty = true;
        self.revision += 1;
        self.bbox_cache.clear();
        Ok(())
    }

    pub fn set_current_layer(&mut self, name: &str) -> EResult<()> {
        let l = self.doc.layers.get(name).ok_or_else(|| EditError(format!("Katman bulunamadı: {}", name)))?;
        if l.frozen {
            return Err(EditError("Dondurulmuş katman geçerli yapılamaz.".into()));
        }
        self.doc.current_layer = l.name.clone();
        self.dirty = true;
        Ok(())
    }

    pub fn add_layer(&mut self, name: &str, aci: i32) -> EResult<()> {
        let name = name.trim();
        if name.is_empty() {
            return Err(EditError("Katman adı boş olamaz.".into()));
        }
        if name.chars().any(|c| "<>/\\\":;?*|,=`".contains(c)) {
            return Err(EditError("Katman adında < > / \\ \" : ; ? * | , = ` karakterleri kullanılamaz.".into()));
        }
        if self.doc.layers.contains(name) {
            return Err(EditError("Bu adda bir katman zaten var.".into()));
        }
        let mut l = Layer::new(name);
        l.aci = aci.clamp(1, 255);
        self.commit("Katman ekle", vec![Change::Layer { name: name.into(), before: None, after: Some(l) }]);
        Ok(())
    }

    pub fn set_layer_color(&mut self, name: &str, aci: i32) -> EResult<()> {
        let l = self.doc.layers.get(name).cloned().ok_or_else(|| EditError("Katman bulunamadı.".into()))?;
        let mut nl = l.clone();
        nl.aci = aci.clamp(1, 255);
        nl.true_color = None;
        self.commit("Katman rengi", vec![Change::Layer { name: name.into(), before: Some(l), after: Some(nl) }]);
        Ok(())
    }

    pub fn layer_entity_counts(&self) -> HashMap<String, usize> {
        let mut m = HashMap::new();
        for e in &self.doc.entities {
            *m.entry(e.c.layer.to_uppercase()).or_insert(0) += 1;
        }
        m
    }

    // --------------------------------------------------------- seçim
    fn entity_visible(&self, e: &Entity) -> bool {
        if e.c.invisible {
            return false;
        }
        self.doc.layers.get(&e.c.layer).map(|l| l.visible()).unwrap_or(true)
    }

    pub fn entity_bbox(&mut self, id: Id) -> Option<BBox> {
        if let Some(b) = self.bbox_cache.get(&id) {
            return Some(*b);
        }
        let i = self.doc.find(id)?;
        let tol = self.tol();
        let segs = entity_segments(&self.doc, &self.doc.entities[i], tol);
        let mut b = BBox::EMPTY;
        for (p, q) in &segs {
            b.add_pt(*p);
            b.add_pt(*q);
        }
        self.bbox_cache.insert(id, b);
        Some(b)
    }

    /// Noktaya en yakın nesne (tol: dünya birimi)
    pub fn pick(&mut self, p: V2, tol: f64) -> Option<Id> {
        let ids: Vec<Id> = self.doc.entities.iter().filter(|e| self.entity_visible(e)).map(|e| e.c.id).collect();
        let stol = self.tol();
        let mut best: Option<(f64, Id)> = None;
        for id in ids.into_iter().rev() {
            let bb = match self.entity_bbox(id) {
                Some(b) if !b.is_empty() => b,
                _ => continue,
            };
            if !bb.expanded(tol).intersects(&BBox::new(p.x, p.y, p.x, p.y)) {
                continue;
            }
            let i = match self.doc.find(id) {
                Some(i) => i,
                None => continue,
            };
            let e = &self.doc.entities[i];
            let mut d = f64::INFINITY;
            // Metin ve dolgu: kutu içinde dokunma da seçer
            let area_like = matches!(e.g, Geom::Text(_) | Geom::MText(_) | Geom::Hatch(_) | Geom::Solid { filled: true, .. });
            if area_like && p.x >= bb.min_x && p.x <= bb.max_x && p.y >= bb.min_y && p.y <= bb.max_y {
                d = tol * 0.9;
            }
            for (a, b) in entity_segments(&self.doc, e, stol) {
                d = d.min(dist_point_segment(p, a, b));
                if d == 0.0 {
                    break;
                }
            }
            if d <= tol && best.map(|(bd, _)| d < bd).unwrap_or(true) {
                best = Some((d, id));
            }
        }
        best.map(|b| b.1)
    }

    /// Pencere seçimi. crossing=false: tamamen içindekiler; true: kesenler de.
    pub fn select_window(&mut self, a: V2, b: V2, crossing: bool) -> Vec<Id> {
        let r = BBox::new(a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y));
        let ids: Vec<Id> = self.doc.entities.iter().filter(|e| self.entity_visible(e)).map(|e| e.c.id).collect();
        let stol = self.tol();
        let mut out = vec![];
        for id in ids {
            let bb = match self.entity_bbox(id) {
                Some(b) if !b.is_empty() => b,
                _ => continue,
            };
            if r.contains_box(&bb) {
                out.push(id);
                continue;
            }
            if crossing && r.intersects(&bb) {
                let i = self.doc.find(id).unwrap();
                let segs = entity_segments(&self.doc, &self.doc.entities[i], stol);
                let corners = [V2::new(r.min_x, r.min_y), V2::new(r.max_x, r.min_y), V2::new(r.max_x, r.max_y), V2::new(r.min_x, r.max_y)];
                let inside = |q: V2| q.x >= r.min_x && q.x <= r.max_x && q.y >= r.min_y && q.y <= r.max_y;
                let hit = segs.iter().any(|(p, q)| inside(*p) || inside(*q) || (0..4).any(|k| segment_intersection(*p, *q, corners[k], corners[(k + 1) % 4]).is_some()));
                if hit {
                    out.push(id);
                }
            }
        }
        out
    }

    // ------------------------------------------------------- yapışma
    /// En yakın yakalama noktası
    pub fn snap(&mut self, p: V2, tol: f64) -> Option<(V2, SnapKind)> {
        let mut best: Option<(f64, V2, SnapKind)> = None;
        let probe = BBox::new(p.x - tol, p.y - tol, p.x + tol, p.y + tol);
        let ids: Vec<Id> = self.doc.entities.iter().filter(|e| self.entity_visible(e)).map(|e| e.c.id).collect();
        let mut near_lines: Vec<(V2, V2)> = vec![];
        for id in ids {
            let bb = match self.entity_bbox(id) {
                Some(b) => b,
                None => continue,
            };
            if !bb.expanded(tol).intersects(&probe) {
                continue;
            }
            let e = &self.doc.entities[self.doc.find(id).unwrap()];
            let mut cands: Vec<(V2, SnapKind)> = vec![];
            snap_candidates(e, &mut cands);
            for (q, k) in cands {
                let d = q.dist(p);
                // Uç/merkez noktalarına öncelik: küçük bir ağırlık farkı
                let w = match k {
                    SnapKind::End | SnapKind::Node | SnapKind::Insert => 0.0,
                    SnapKind::Center | SnapKind::Intersection => 0.05 * tol,
                    _ => 0.1 * tol,
                };
                if d <= tol && best.map(|b| d + w < b.0).unwrap_or(true) {
                    best = Some((d + w, q, k));
                }
            }
            // Kesişim adayları için yakın düz parçalar
            if let Geom::Line { a, b } = &e.g {
                near_lines.push((a.xy(), b.xy()));
            } else if let Geom::Polyline(pl) = &e.g {
                if !pl.is3d && pl.mesh_m == 0 {
                    let n = pl.verts.len();
                    let segs = if pl.closed { n } else { n.saturating_sub(1) };
                    for i in 0..segs {
                        let (va, vb) = (pl.verts[i], pl.verts[(i + 1) % n]);
                        if va.bulge == 0.0 {
                            near_lines.push((va.p.xy(), vb.p.xy()));
                        }
                    }
                }
            }
        }
        if near_lines.len() <= 400 {
            for i in 0..near_lines.len() {
                for j in i + 1..near_lines.len() {
                    if let Some(q) = segment_intersection(near_lines[i].0, near_lines[i].1, near_lines[j].0, near_lines[j].1) {
                        let d = q.dist(p);
                        if d <= tol && best.map(|b| d + 0.05 * tol < b.0).unwrap_or(true) {
                            best = Some((d + 0.05 * tol, q, SnapKind::Intersection));
                        }
                    }
                }
            }
        }
        best.map(|b| (b.1, b.2))
    }
}

fn unique_against(name: &str, changes: &[Change]) -> String {
    let taken: HashSet<String> = changes
        .iter()
        .filter_map(|c| if let Change::Block { name, .. } = c { Some(name.to_uppercase()) } else { None })
        .collect();
    if !taken.contains(&name.to_uppercase()) {
        return name.to_string();
    }
    let prefix: String = name.trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
    let mut i: u64 = name[prefix.len()..].parse().unwrap_or(1);
    loop {
        i += 1;
        let n = format!("{}{}", prefix, i);
        if !taken.contains(&n.to_uppercase()) {
            return n;
        }
    }
}

fn snap_candidates(e: &Entity, out: &mut Vec<(V2, SnapKind)>) {
    let ocs = if e.uses_ocs() { M2::ocs(e.c.extrusion) } else { M2::IDENTITY };
    let t = |p: V2| ocs.apply(p);
    match &e.g {
        Geom::Line { a, b } => {
            out.push((a.xy(), SnapKind::End));
            out.push((b.xy(), SnapKind::End));
            out.push((a.xy().lerp(b.xy(), 0.5), SnapKind::Mid));
        }
        Geom::Point { p } => out.push((t(p.xy()), SnapKind::Node)),
        Geom::Circle { c, r } => {
            out.push((t(c.xy()), SnapKind::Center));
            for k in 0..4 {
                out.push((t(c.xy().add(V2::polar(k as f64 * std::f64::consts::FRAC_PI_2, *r))), SnapKind::Quadrant));
            }
        }
        Geom::Arc { c, r, start, end } => {
            out.push((t(c.xy()), SnapKind::Center));
            out.push((t(c.xy().add(V2::polar(*start, *r))), SnapKind::End));
            out.push((t(c.xy().add(V2::polar(*end, *r))), SnapKind::End));
            let mid = start + normalize_angle(end - start) / 2.0;
            out.push((t(c.xy().add(V2::polar(mid, *r))), SnapKind::Mid));
        }
        Geom::Ellipse { c, major, ratio, start, end } => {
            out.push((c.xy(), SnapKind::Center));
            let pts = ellipse_points(c.xy(), major.xy(), *ratio, *start, *end, 0.0, true);
            if let (Some(f), Some(l)) = (pts.first(), pts.last()) {
                out.push((*f, SnapKind::End));
                out.push((*l, SnapKind::End));
            }
        }
        Geom::Polyline(p) => {
            if p.mesh_m > 0 || !p.faces.is_empty() {
                for v in &p.verts {
                    out.push((v.p.xy(), SnapKind::End));
                }
                return;
            }
            let m = if p.is3d { M2::IDENTITY } else { ocs };
            let n = p.verts.len();
            for v in &p.verts {
                out.push((m.apply(v.p.xy()), SnapKind::End));
            }
            let segs = if p.closed { n } else { n.saturating_sub(1) };
            for i in 0..segs {
                let (a, b) = (p.verts[i], p.verts[(i + 1) % n]);
                let mid = if a.bulge != 0.0 && !p.is3d {
                    match bulge_center(a.p.xy(), b.p.xy(), a.bulge) {
                        Some((c, r)) => {
                            out.push((m.apply(c), SnapKind::Center));
                            let theta = 4.0 * a.bulge.atan();
                            c.add(V2::polar(a.p.xy().sub(c).angle() + theta / 2.0, r))
                        }
                        None => a.p.xy().lerp(b.p.xy(), 0.5),
                    }
                } else {
                    a.p.xy().lerp(b.p.xy(), 0.5)
                };
                out.push((m.apply(mid), SnapKind::Mid));
            }
        }
        Geom::Spline(s) => {
            if let Some(p) = s.ctrl.first().or(s.fit.first()) {
                out.push((p.xy(), SnapKind::End));
            }
            if let Some(p) = s.ctrl.last().or(s.fit.last()) {
                out.push((p.xy(), SnapKind::End));
            }
        }
        Geom::Solid { pts, .. } => {
            for p in pts {
                out.push((t(p.xy()), SnapKind::End));
            }
        }
        Geom::Text(tx) => out.push((t(tx.insert.xy()), SnapKind::Insert)),
        Geom::MText(tx) => out.push((tx.insert.xy(), SnapKind::Insert)),
        Geom::Insert(i) => out.push((t(i.insert.xy()), SnapKind::Insert)),
        Geom::Dimension(d) => {
            out.push((d.p13.xy(), SnapKind::End));
            out.push((d.p14.xy(), SnapKind::End));
        }
        Geom::Leader { verts, .. } => {
            for v in verts {
                out.push((v.xy(), SnapKind::End));
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine() -> Engine {
        Engine::new(Document::new_drawing())
    }

    #[test]
    fn add_undo_redo() {
        let mut en = engine();
        let id = en.add_line(V2::new(0.0, 0.0), V2::new(10.0, 0.0)).unwrap();
        assert_eq!(en.doc.entities.len(), 1);
        en.undo().unwrap();
        assert_eq!(en.doc.entities.len(), 0);
        en.redo().unwrap();
        assert_eq!(en.doc.entities[0].c.id, id);
    }

    #[test]
    fn move_rotate_scale_mirror() {
        let mut en = engine();
        let id = en.add_line(V2::new(0.0, 0.0), V2::new(10.0, 0.0)).unwrap();
        en.move_by(&[id], V2::new(5.0, 5.0)).unwrap();
        en.rotate(&[id], V2::new(5.0, 5.0), std::f64::consts::FRAC_PI_2).unwrap();
        en.scale(&[id], V2::new(5.0, 5.0), 2.0).unwrap();
        match &en.doc.entities[0].g {
            Geom::Line { a, b } => {
                assert!((a.x - 5.0).abs() < 1e-9 && (a.y - 5.0).abs() < 1e-9);
                assert!((b.x - 5.0).abs() < 1e-9 && (b.y - 25.0).abs() < 1e-9);
            }
            _ => panic!(),
        }
        let new = en.mirror(&[id], V2::new(0.0, 0.0), V2::new(0.0, 1.0), true).unwrap();
        assert_eq!(en.doc.entities.len(), 2);
        let i = en.doc.find(new[0]).unwrap();
        match &en.doc.entities[i].g {
            Geom::Line { a, .. } => assert!((a.x + 5.0).abs() < 1e-9),
            _ => panic!(),
        }
        // 5 işlem geri alınır
        for _ in 0..5 {
            en.undo().unwrap();
        }
        assert!(en.doc.entities.is_empty());
    }

    #[test]
    fn arc_mirror_keeps_geometry() {
        let mut en = engine();
        let id = en.add_arc_3p(V2::new(10.0, 0.0), V2::new(0.0, 10.0), V2::new(-10.0, 0.0)).unwrap();
        en.mirror(&[id], V2::new(0.0, 0.0), V2::new(1.0, 0.0), false).unwrap();
        match &en.doc.entities[0].g {
            Geom::Arc { start, end, .. } => {
                // Üst yarım daire alta aynalanır: 180°..360°
                assert!((deg(*start) - 180.0).abs() < 1e-6, "{}", deg(*start));
                assert!((deg(*end) - 360.0).abs() < 1e-6 || deg(*end).abs() < 1e-6, "{}", deg(*end));
            }
            _ => panic!(),
        }
    }

    #[test]
    fn copy_delete_pick_snap() {
        let mut en = engine();
        let a = en.add_rect(V2::new(0.0, 0.0), V2::new(10.0, 5.0)).unwrap();
        let c = en.add_circle(V2::new(30.0, 0.0), 2.0).unwrap();
        assert_eq!(en.pick(V2::new(10.05, 2.0), 0.2), Some(a));
        assert_eq!(en.pick(V2::new(32.0, 0.1), 0.2), Some(c));
        assert_eq!(en.pick(V2::new(20.0, 20.0), 0.2), None);
        let (p, k) = en.snap(V2::new(9.9, 5.1), 0.5).unwrap();
        assert_eq!(k, SnapKind::End);
        assert!((p.x - 10.0).abs() < 1e-9 && (p.y - 5.0).abs() < 1e-9);
        let (p, k) = en.snap(V2::new(30.1, 0.1), 0.5).unwrap();
        assert_eq!(k, SnapKind::Center);
        assert!((p.x - 30.0).abs() < 1e-9);
        let copies = en.copy_by(&[a, c], V2::new(0.0, 100.0)).unwrap();
        assert_eq!(copies.len(), 2);
        assert_eq!(en.doc.entities.len(), 4);
        en.delete(&copies).unwrap();
        assert_eq!(en.doc.entities.len(), 2);
        en.undo().unwrap();
        assert_eq!(en.doc.entities.len(), 4);
        let sel = en.select_window(V2::new(-1.0, -1.0), V2::new(11.0, 6.0), false);
        assert_eq!(sel, vec![a]);
        let sel = en.select_window(V2::new(5.0, -1.0), V2::new(40.0, 1.0), true);
        assert_eq!(sel.len(), 2);
    }

    #[test]
    fn locked_layer_blocks_edit() {
        let mut en = engine();
        let id = en.add_line(V2::new(0.0, 0.0), V2::new(1.0, 0.0)).unwrap();
        en.set_layer_flags("0", None, Some(true), None).unwrap();
        assert!(en.move_by(&[id], V2::new(1.0, 0.0)).is_err());
        assert!(en.add_line(V2::new(0.0, 0.0), V2::new(1.0, 1.0)).is_err());
    }

    #[test]
    fn dimension_create_move_copy() {
        let mut en = engine();
        let id = en.add_aligned_dimension(V2::new(0.0, 0.0), V2::new(100.0, 0.0), V2::new(50.0, 20.0), 5.0, 2).unwrap();
        let blocks_before = en.doc.blocks.len();
        en.move_by(&[id], V2::new(10.0, 0.0)).unwrap();
        let copies = en.copy_by(&[id], V2::new(0.0, 50.0)).unwrap();
        assert_eq!(en.doc.blocks.len(), blocks_before + 1);
        en.delete(&copies).unwrap();
        assert_eq!(en.doc.blocks.len(), blocks_before);
        // DXF'e yazılıp okunabilmeli
        let out = crate::dxf_write::write_dxf(&en.doc);
        let back = crate::dxf_read::read_dxf(&out.data).unwrap();
        assert_eq!(back.entities.len(), 1);
    }
}
