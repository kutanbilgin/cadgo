use cadgo_core::dxf_read::read_dxf;
use cadgo_core::dxf_write::write_dxf;

#[test]
fn roundtrip_sample() {
    let src = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/samples/ornek_plan.dxf")).unwrap();
    let doc = read_dxf(&src).unwrap();
    let out = write_dxf(&doc);
    let out_path = std::env::temp_dir().join("cadgo_roundtrip.dxf");
    std::fs::write(&out_path, &out.data).unwrap();
    let doc2 = read_dxf(&out.data).unwrap();
    assert_eq!(doc.entity_stats(), doc2.entity_stats());
    assert_eq!(doc.layers.len(), doc2.layers.len());
    let a: Vec<String> = doc.entities.iter().filter_map(|e| match &e.g { cadgo_core::model::Geom::Text(t) => Some(t.text.clone()), _ => None }).collect();
    let b: Vec<String> = doc2.entities.iter().filter_map(|e| match &e.g { cadgo_core::model::Geom::Text(t) => Some(t.text.clone()), _ => None }).collect();
    assert_eq!(a, b);
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
}
