//! Geliştirici aracı: DWG'yi okuyup DXF olarak yazar.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = cadgo_core::dwg::read_dwg(&std::fs::read(&a[1]).unwrap()).unwrap();
    let r = cadgo_core::dxf_write::write_dxf(&d);
    std::fs::write(&a[2], &r.data).unwrap();
    println!("uyarılar: {:?}", r.warnings);
}
