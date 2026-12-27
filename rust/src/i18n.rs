//! Motor mesajlarının çevirisi.
//!
//! Mesajlar kaynakta Türkçe yazılır. Arayüze giden metinler (hatalar,
//! uyarılar, özellik adları, yakalama türleri…) FFI katmanında
//! [`localize`] ile seçili dile çevrilir. Çeviriler `rust/l10n/engine.tsv`
//! dosyasındadır: sütunlar tr, en, de, ru, es. `{}` yer tutucusu,
//! `format!` ile üretilen mesajların değişken kısmıdır ve sırası korunur.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

static LANG: AtomicU8 = AtomicU8::new(0);
const LANGS: [&str; 5] = ["tr", "en", "de", "ru", "es"];

/// Dil kodu: "tr", "en", "de", "ru", "es" (bilinmeyen kod İngilizce sayılır).
pub fn set_lang(code: &str) {
    let i = LANGS.iter().position(|l| *l == code).unwrap_or(1);
    LANG.store(i as u8, Ordering::Relaxed);
}

pub fn lang() -> &'static str {
    LANGS[LANG.load(Ordering::Relaxed) as usize]
}

struct Table {
    exact: HashMap<&'static str, [&'static str; 4]>,
    /// (şablon parçaları, çeviriler), en uzun sabit metin önce
    templates: Vec<(Vec<&'static str>, [&'static str; 4])>,
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let mut exact = HashMap::new();
        let mut templates = vec![];
        for line in include_str!("../l10n/engine.tsv").lines() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let c: Vec<&'static str> = line.split('\t').collect();
            if c.len() != 5 {
                continue;
            }
            let tr = [c[1], c[2], c[3], c[4]];
            if c[0].contains("{}") {
                templates.push((c[0].split("{}").collect::<Vec<_>>(), tr));
            } else {
                exact.insert(c[0], tr);
            }
        }
        templates.sort_by_key(|(p, _)| std::cmp::Reverse(p.iter().map(|s| s.len()).sum::<usize>()));
        Table { exact, templates }
    })
}

/// Şablonu mesaja uydurur; uyarsa değişken parçaları döner.
fn match_template<'a>(parts: &[&str], msg: &'a str) -> Option<Vec<&'a str>> {
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if !msg.starts_with(first) || !msg.ends_with(last) || msg.len() < first.len() + last.len() {
        return None;
    }
    let mut rest = &msg[first.len()..msg.len() - last.len()];
    let mut args = vec![];
    for mid in &parts[1..parts.len() - 1] {
        let i = rest.find(mid)?;
        args.push(&rest[..i]);
        rest = &rest[i + mid.len()..];
    }
    args.push(rest);
    Some(args)
}

/// Türkçe mesajı geçerli dile çevirir; çevirisi yoksa olduğu gibi döner.
pub fn localize(msg: &str) -> String {
    localize_to(LANG.load(Ordering::Relaxed) as usize, msg)
}

fn localize_to(li: usize, msg: &str) -> String {
    if li == 0 || msg.is_empty() {
        return msg.to_string();
    }
    let t = table();
    if let Some(tr) = t.exact.get(msg) {
        return tr[li - 1].to_string();
    }
    for (parts, tr) in &t.templates {
        if let Some(args) = match_template(parts, msg) {
            let mut out = String::new();
            let mut args = args.into_iter();
            for (i, p) in tr[li - 1].split("{}").enumerate() {
                if i > 0 {
                    out.push_str(&localize_to(li, args.next().unwrap_or_default()));
                }
                out.push_str(p);
            }
            return out;
        }
    }
    msg.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kaynakta arayüze giden her Türkçe metnin tabloda bulunduğunu ve
    /// tüm dillerde çevrildiğini denetler.
    #[test]
    fn every_message_is_translated() {
        let t = table();
        for (k, v) in &t.exact {
            assert!(v.iter().all(|s| !s.is_empty()), "boş çeviri: {k}");
        }
        for (p, v) in &t.templates {
            let n = p.len() - 1;
            for s in v {
                assert_eq!(s.matches("{}").count(), n, "yer tutucu sayısı uyuşmuyor: {:?} -> {s}", p.join("{}"));
            }
        }
        let missing: Vec<String> = crate::i18n::tests::source_messages()
            .into_iter()
            .filter(|m| !t.exact.contains_key(m.as_str()) && !t.templates.iter().any(|(p, _)| p.join("{}") == *m))
            .collect();
        assert!(missing.is_empty(), "çevirisi olmayan motor mesajları:\n{}", missing.join("\n"));
    }

    /// Kaynak dosyalardaki Türkçe karakter içeren mesaj sabitleri
    /// (test kodu ve açıklamalar hariç).
    pub fn source_messages() -> Vec<String> {
        let files = [
            include_str!("props.rs"),
            include_str!("edit.rs"),
            include_str!("ffi.rs"),
            include_str!("model.rs"),
            include_str!("transform.rs"),
            include_str!("dxf_read.rs"),
            include_str!("dxf_write.rs"),
            include_str!("dwg/container.rs"),
            include_str!("dwg/objects.rs"),
            include_str!("dwg/bits.rs"),
        ];
        let mut out = vec![];
        for src in files {
            let body = src.split("#[cfg(test)]").next().unwrap_or(src);
            for line in body.lines() {
                let l = line.trim_start();
                if l.starts_with("//") || l.contains("i18n: yok") {
                    continue;
                }
                let mut rest = line;
                while let Some(a) = rest.find('"') {
                    let after = &rest[a + 1..];
                    let Some(b) = after.find('"') else { break };
                    let s = &after[..b];
                    if s.chars().any(|c| "çğıöşüÇĞİÖŞÜ".contains(c)) && !s.contains('\\') {
                        out.push(s.replace("{:#x}", "{}"));
                    }
                    rest = &after[b + 1..];
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }

    #[test]
    fn templates_fill_and_nest() {
        assert_eq!(localize_to(1, "Uç nokta"), "Endpoint");
        assert_eq!(localize_to(1, "'DUVAR' katmanı kilitli."), "Layer 'DUVAR' is locked.");
        assert_eq!(localize_to(2, "Uzunluk sıfırdan büyük olmalı."), "Länge muss größer als null sein.");
        assert_eq!(
            localize_to(4, "DWG dosyası okunamadı: DWG bölüm tablosu bozuk."),
            "No se pudo leer el archivo DWG: La tabla de secciones del DWG está dañada."
        );
        assert_eq!(localize_to(0, "Uç nokta"), "Uç nokta");
    }
}
