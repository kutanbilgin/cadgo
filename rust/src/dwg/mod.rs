//! DWG okuyucu: kendi yazdığımız, harici kütüphanesiz.
//!
//! Desteklenen: AutoCAD 2000 (AC1015), 2004 (AC1018), 2010 (AC1024),
//! 2013 (AC1027), 2018 (AC1032). 2007 (AC1021) ve R14 ve öncesi henüz yok.

pub mod bits;
pub mod container;
mod objects;

use crate::model::Document;

pub fn read_dwg(data: &[u8]) -> Result<Document, String> {
    let sec = container::read_sections(data)?;
    objects::build(data, &sec)
}
