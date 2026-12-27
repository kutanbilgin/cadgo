use cadgo_core::dxf_read::read_dxf;
use cadgo_core::model::*;
use cadgo_core::scene::*;

fn sample() -> Vec<u8> {
    std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/samples/ornek_plan.dxf")).unwrap()
}

#[test]
fn reads_sample_and_builds_scene() {
    let doc = read_dxf(&sample()).unwrap();
    assert_eq!(doc.version, "AC1024");
    assert!(doc.layers.contains("DUVAR"));
    assert!(doc.blocks.contains("KAPI_90"));
    let stats: std::collections::HashMap<_, _> = doc.entity_stats().into_iter().collect();
    assert_eq!(stats["HATCH"], 2);
    assert_eq!(stats["DIMENSION"], 4);
    let texts: Vec<String> = doc.entities.iter().filter_map(|e| if let Geom::Text(t) = &e.g { Some(t.text.clone()) } else { None }).collect();
    assert!(texts.contains(&"Çalışma Köşesi — ğüşiöç İĞÜŞÖÇ".to_string()));
    let mut b = SceneBuilder::new(&doc);
    b.build_all();
    assert!(b.segment_total > 1000);
    assert!(b.texts.len() > 8);
    assert!(!b.fills.is_empty());
    assert!(b.ext.min_x < 0.0 && b.ext.max_x > 12000.0);
    let bytes = encode_scene(&b, &doc);
    assert_eq!(&bytes[0..4], b"CGS1");
}

#[test]
fn reads_r2000_with_unicode_escapes() {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../test/fixtures/plan_r2000.dxf")).unwrap();
    let doc = read_dxf(&bytes).unwrap();
    assert_eq!(doc.version, "AC1015");
    let found = doc.entities.iter().any(|e| matches!(&e.g, Geom::Text(t) if t.text == "Çalışma Köşesi — ğüşiöç İĞÜŞÖÇ"));
    assert!(found);
}

#[test]
fn cp1254_bytes() {
    let mut bytes = b"0\nSECTION\n2\nHEADER\n9\n$DWGCODEPAGE\n3\nANSI_1254\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n0\nTEXT\n8\n0\n10\n0\n20\n0\n40\n1\n1\n".to_vec();
    bytes.extend_from_slice(&[0xC7, 0x61, 0x6C, 0xFD, 0xFE, 0x6D, 0x61, 0x20, 0xDD, 0xD0, 0xDE]);
    bytes.extend_from_slice(b"\n0\nENDSEC\n0\nEOF\n");
    let doc = read_dxf(&bytes).unwrap();
    assert_eq!(doc.codepage, "ANSI_1254");
    match &doc.entities[0].g {
        Geom::Text(t) => assert_eq!(t.text, "Çalışma İĞŞ"),
        _ => panic!(),
    }
}
