//! Geliştirici aracı: DWG/DXF dosyalarının okunuş özetini yazar.
use cadgo_core::model::*;
fn stats(d: &Document) -> String {
    let mut m = std::collections::BTreeMap::new();
    for e in &d.entities { *m.entry(e.type_name().to_string()).or_insert(0) += 1; }
    let mut s = format!("ents={} paper={} layers={} blocks={} lts={} styles={}\n  ", d.entities.len(), d.paper.len(), d.layers.items.len(), d.blocks.items.len(), d.linetypes.items.len(), d.styles.items.len());
    for (k, v) in m { s += &format!("{}:{} ", k, v); }
    s
}
fn main() {
    for p in std::env::args().skip(1) {
        let data = std::fs::read(&p).unwrap();
        let t = std::time::Instant::now();
        let r = if p.ends_with(".dwg") { cadgo_core::dwg::read_dwg(&data) } else { cadgo_core::dxf_read::read_dxf(&data).map_err(|e| format!("{:?}", e)) };
        match r {
            Ok(d) => {
                println!("{} [{:?}] {}", p, t.elapsed(), stats(&d));
                println!("  layers: {:?}", d.layers.items.iter().map(|l| format!("{}:{}{}{}", l.name, l.aci, if l.on {""} else {" off"}, if l.frozen {" frz"} else {""})).collect::<Vec<_>>());
                if std::env::var("B").is_ok() { for b in &d.blocks.items { println!("  BLK {} n={} flags={} base={:?}", b.name, b.entities.len(), b.flags, b.base); } }
                for w in d.warnings.iter().take(12) { println!("  ! {}", w); }
                if std::env::var("V").is_ok() { for e in d.entities.iter().take(80) { println!("  {} L={} c={} {:?}", e.type_name(), e.c.layer, e.c.aci, e.g); } }
            }
            Err(e) => println!("{} HATA: {}", p, e),
        }
    }
}
