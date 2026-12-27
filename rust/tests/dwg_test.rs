//! DWG okuyucu testleri.
//!
//! Örnek dosyalar depoda tutulmaz; `tool/fetch_dwg_samples.sh` ile
//! `rust/target/dwg-samples` altına indirilir. Dosyalar yoksa testler
//! atlanır; CI'da `CADGO_REQUIRE_DWG_SAMPLES=1` ile zorunlu tutulur.

use cadgo_core::dwg::read_dwg;
use cadgo_core::dxf_read::read_dxf;
use cadgo_core::model::*;
use std::collections::BTreeMap;
use std::path::PathBuf;

fn samples() -> Option<PathBuf> {
    let dir = std::env::var("CADGO_DWG_SAMPLES")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/dwg-samples"));
    if dir.join("example_2018.dwg").exists() {
        return Some(dir);
    }
    if std::env::var("CADGO_REQUIRE_DWG_SAMPLES").is_ok() {
        panic!("DWG örnekleri yok: tool/fetch_dwg_samples.sh çalıştırın ({})", dir.display());
    }
    eprintln!("DWG örnekleri bulunamadı, test atlandı ({})", dir.display());
    None
}

/// Tutamaç → (tür, katman, renk, geometri sayıları)
fn index(d: &Document) -> BTreeMap<u64, (String, String, i32, Vec<f64>)> {
    let mut m = BTreeMap::new();
    let mut add = |e: &Entity| {
        let mut g0 = e.g.clone();
        match &mut g0 {
            Geom::Insert(i) => i.block.clear(),
            Geom::Dimension(d) => d.block.clear(),
            _ => {}
        }
        let g = format!("{:?}", g0);
        let nums: Vec<f64> = g
            .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e'))
            .filter_map(|t| t.parse::<f64>().ok())
            .collect();
        m.insert(e.c.handle, (e.type_name().to_string(), e.c.layer.clone(), e.c.aci, nums));
    };
    for e in &d.entities {
        add(e);
    }
    for b in &d.blocks.items {
        for e in &b.entities {
            add(e);
        }
    }
    m
}

#[test]
fn dwg_matches_dxf_all_versions() {
    let Some(dir) = samples() else { return };
    for v in ["2000", "2004", "2010", "2013", "2018"] {
        let dwg = read_dwg(&std::fs::read(dir.join(format!("example_{v}.dwg"))).unwrap()).unwrap_or_else(|e| panic!("{v}: {e}"));
        let dxf = read_dxf(&std::fs::read(dir.join(format!("example_{v}.dxf"))).unwrap()).unwrap();
        assert_eq!(dwg.source_format, "dwg");
        assert_eq!(dwg.entities.len(), dxf.entities.len(), "{v}: model nesne sayısı");
        assert_eq!(dwg.layers.items.len(), dxf.layers.items.len(), "{v}: katman sayısı");
        assert!(!dwg.warnings.iter().any(|w| w.contains("okunamadı")), "{v}: {:?}", dwg.warnings);
        let (a, b) = (index(&dxf), index(&dwg));
        let mut same = 0;
        for (h, (ta, la, ca, na)) in &a {
            if ta == "VIEWPORT" {
                continue;
            }
            let (tb, lb, cb, nb) = b.get(h).unwrap_or_else(|| panic!("{v}: {h:X} {ta} eksik"));
            assert_eq!(ta, tb, "{v}: {h:X} tür");
            assert_eq!(la, lb, "{v}: {h:X} katman");
            assert_eq!(ca, cb, "{v}: {h:X} renk");
            if na.len() == nb.len() && na.iter().zip(nb).all(|(p, q)| (p - q).abs() <= 1e-6 * (1.0 + p.abs())) {
                same += 1;
            }
        }
        let total = a.values().filter(|x| x.0 != "VIEWPORT").count();
        // Bilinen farklar: 2 spline DWG'de yalnız uydurma noktalarıyla saklanır,
        // yay ölçüsünün kılavuz noktası, R2018'de "\U+00B0" yerine gerçek "°".
        assert!(same + 4 >= total, "{v}: yalnızca {same}/{total} nesne birebir");
    }
}

#[test]
fn small_samples_read() {
    let Some(dir) = samples() else { return };
    for f in ["sample_2000.dwg", "sample_2018.dwg"] {
        let p = dir.join(f);
        if !p.exists() {
            continue;
        }
        let d = read_dwg(&std::fs::read(p).unwrap()).unwrap();
        assert_eq!(d.entities.len(), 6, "{f}");
        assert!(d.layers.contains("Tavolo 1"));
    }
}

#[test]
fn r2007_is_reported_honestly() {
    let Some(dir) = samples() else { return };
    let p = dir.join("example_2007.dwg");
    if !p.exists() {
        return;
    }
    let e = read_dwg(&std::fs::read(p).unwrap()).unwrap_err();
    assert!(e.contains("2007"), "{e}");
}

/// Bozuk ve kesik dosyalar çökmeye ya da takılmaya yol açmamalı.
#[test]
fn corrupted_files_never_panic() {
    let Some(dir) = samples() else { return };
    let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for f in ["example_2000.dwg", "example_2004.dwg", "example_2018.dwg"] {
        let orig = std::fs::read(dir.join(f)).unwrap();
        for i in 0..120 {
            let mut d = orig.clone();
            match i % 3 {
                0 => {
                    let n = (rnd() as usize % d.len()).max(1);
                    d.truncate(n);
                }
                1 => {
                    for _ in 0..(1 + rnd() % 64) {
                        let k = rnd() as usize % d.len();
                        d[k] ^= (rnd() & 0xFF) as u8 | 1;
                    }
                }
                _ => {
                    let k = rnd() as usize % d.len();
                    let n = (rnd() as usize % 4096).min(d.len() - k);
                    for b in &mut d[k..k + n] {
                        *b = (rnd() & 0xFF) as u8;
                    }
                }
            }
            let t = std::time::Instant::now();
            let _ = read_dwg(&d);
            assert!(t.elapsed().as_secs() < 10, "{f} #{i}: çok yavaş");
        }
    }
}
