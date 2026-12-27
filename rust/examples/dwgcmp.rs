//! DWG ile aynı çizimin DXF'ini tutamaç bazında karşılaştırır.
use cadgo_core::model::*;
use std::collections::BTreeMap;

fn collect(d: &Document) -> BTreeMap<u64, (String, String)> {
    let mut m = BTreeMap::new();
    let mut add = |e: &Entity, ctx: &str| {
        let mut g = format!("{:?}", e.g);
        if let Geom::Dimension(_) | Geom::Insert(_) = e.g {
            // blok adları farklı numaralanabilir
            g = g.split("block: ").map(|s| s.splitn(2, ',').nth(1).unwrap_or(s).to_string()).collect::<Vec<_>>().join("");
        }
        m.insert(e.c.handle, (format!("{} {} L={} c={} tc={:?} lt={} lw={} th={} ex={:?}", ctx, e.type_name(), e.c.layer, e.c.aci, e.c.true_color, e.c.linetype, e.c.lineweight, e.c.thickness, e.c.extrusion), g));
    };
    for e in &d.entities { add(e, "M"); }
    for b in &d.blocks.items { for e in &b.entities { add(e, "B"); } }
    m
}

fn nums(s: &str) -> (String, Vec<f64>) {
    let mut words = String::new();
    let mut v = vec![];
    let mut cur = String::new();
    for ch in s.chars().chain(std::iter::once(' ')) {
        if ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == 'e' && !cur.is_empty() {
            cur.push(ch);
        } else {
            if !cur.is_empty() {
                if let Ok(x) = cur.parse::<f64>() { v.push(x); } else { words.push_str(&cur); }
                cur.clear();
            }
            words.push(ch);
        }
    }
    (words, v)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let dxf = cadgo_core::dxf_read::read_dxf(&std::fs::read(&a[0]).unwrap()).unwrap();
    let dwg = cadgo_core::dwg::read_dwg(&std::fs::read(&a[1]).unwrap()).unwrap();
    let (x, y) = (collect(&dxf), collect(&dwg));
    let (mut ok, mut bad, mut miss) = (0, 0, 0);
    for (h, (ha, ga)) in &x {
        let Some((hb, gb)) = y.get(h) else { miss += 1; println!("EKSİK {:X} {}", h, ha); continue };
        let (wa, na) = nums(&format!("{} {}", ha, ga));
        let (wb, nb) = nums(&format!("{} {}", hb, gb));
        let same = wa == wb && na.len() == nb.len() && na.iter().zip(&nb).all(|(p, q)| (p - q).abs() <= 1e-6 * (1.0 + p.abs()));
        if same { ok += 1 } else {
            bad += 1;
            if bad <= 12 { println!("FARK {:X}\n  dxf: {} {}\n  dwg: {} {}", h, ha, &ga[..ga.len().min(400)], hb, &gb[..gb.len().min(400)]); }
        }
    }
    println!("{}: aynı={} farklı={} eksik={} fazla={}", a[1], ok, bad, miss, y.keys().filter(|k| !x.contains_key(k)).count());
}
