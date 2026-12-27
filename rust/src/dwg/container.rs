//! DWG dosya kapsayıcısı: bölümlerin bulunması ve açılması.
//!
//! - R2000 (AC1015): bölüm konum kayıtları, nesneler mutlak adreslerde
//! - R2004+ (AC1018, AC1024, AC1027, AC1032): şifreli başlık, sayfa
//!   haritası, bölüm haritası, sıkıştırılmış veri sayfaları

use super::bits::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ver {
    R2000,
    R2004,
    R2007,
    R2010,
    R2013,
    R2018,
}

pub struct Sections {
    pub ver: Ver,
    pub maint: u8,
    pub codepage: String,
    pub classes: Vec<u8>,
    pub handles: Vec<u8>,
    /// R2004+: AcDbObjects bölümü; R2000: boş (nesneler dosyada mutlak adreste)
    pub objects: Vec<u8>,
}

pub fn version_of(tag: &str) -> Result<Ver, String> {
    Ok(match tag {
        "AC1015" => Ver::R2000,
        "AC1018" => Ver::R2004,
        "AC1021" => Ver::R2007,
        "AC1024" => Ver::R2010,
        "AC1027" => Ver::R2013,
        "AC1032" => Ver::R2018,
        "AC1012" | "AC1014" => {
            return Err("AutoCAD R13/R14 biçimindeki DWG dosyaları henüz desteklenmiyor. Dosyayı AutoCAD 2000 veya daha yeni bir biçimde kaydedin.".into())
        }
        t if t.starts_with("AC10") || t.starts_with("AC1.") || t.starts_with("AC2") => {
            return Err(format!("Bu DWG sürümü ({}) çok eski ve desteklenmiyor.", t))
        }
        t => return Err(format!("Tanınmayan DWG sürümü: {}", t)),
    })
}

/// DWG kod sayfası numarasından ad
pub fn codepage_name(n: u16) -> &'static str {
    match n {
        28 => "ANSI_1250",
        29 => "ANSI_1251",
        30 => "ANSI_1252",
        31 => "ANSI_1253",
        32 => "ANSI_1254",
        _ => "ANSI_1252",
    }
}

pub fn read_sections(data: &[u8]) -> Result<Sections, String> {
    if data.len() < 0x100 {
        return Err("DWG dosyası çok kısa veya bozuk.".into());
    }
    let tag = String::from_utf8_lossy(&data[0..6]).to_string();
    let ver = version_of(&tag)?;
    let maint = data[0x0B];
    let codepage = codepage_name(le_u16(data, 0x13)).to_string();
    match ver {
        Ver::R2000 => read_r2000(data, ver, maint, codepage),
        Ver::R2007 => Err("AutoCAD 2007–2009 (AC1021) biçimindeki DWG dosyaları henüz desteklenmiyor. Dosyayı AutoCAD 2010 veya daha yeni ya da 2004 biçiminde kaydedin.".into()),
        _ => read_r2004(data, ver, maint, codepage),
    }
}

fn read_r2000(data: &[u8], ver: Ver, maint: u8, codepage: String) -> Result<Sections, String> {
    let n = le_u32(data, 0x15) as usize;
    if n == 0 || n > 16 {
        return Err("DWG bölüm tablosu bozuk.".into());
    }
    let mut classes = None;
    let mut handles = None;
    for k in 0..n {
        let o = 0x19 + k * 9;
        let num = data[o];
        let seek = le_u32(data, o + 1) as usize;
        let size = le_u32(data, o + 5) as usize;
        if seek >= data.len() {
            continue;
        }
        let end = (seek + size).min(data.len());
        match num {
            1 => classes = Some(data[seek..end].to_vec()),
            2 => handles = Some(data[seek..end].to_vec()),
            _ => {}
        }
    }
    Ok(Sections {
        ver,
        maint,
        codepage,
        classes: classes.ok_or("DWG sınıf bölümü bulunamadı.")?,
        handles: handles.ok_or("DWG nesne haritası bulunamadı.")?,
        objects: vec![],
    })
}

struct SectionDesc {
    size: u64,
    max_size: usize,
    compressed: bool,
    encrypted: u32,
    name: String,
    pages: Vec<(i32, usize, u64)>, // (sayfa no, sıkıştırılmış boyut, başlangıç)
}

fn read_r2004(data: &[u8], ver: Ver, maint: u8, codepage: String) -> Result<Sections, String> {
    // 0x80'deki şifreli başlık
    let mut hdr = [0u8; 0x6C];
    let mut seed: u32 = 1;
    for (i, b) in hdr.iter_mut().enumerate() {
        seed = seed.wrapping_mul(0x343FD).wrapping_add(0x269EC3);
        *b = data[0x80 + i] ^ ((seed >> 16) & 0xFF) as u8;
    }
    if &hdr[0..11] != b"AcFssFcAJMB" {
        return Err("DWG başlığı çözülemedi (dosya bozuk veya şifreli olabilir).".into());
    }
    let page_map_addr = le_u64(&hdr, 0x54) as usize + 0x100;
    let section_map_id = le_u32(&hdr, 0x5C) as i32;

    // sayfa haritası
    let pm = system_page(data, page_map_addr, 0x4163_0E3B)?;
    let mut pages: Vec<(i32, usize)> = vec![]; // (no, adres)
    let mut addr = 0x100usize;
    let mut o = 0;
    while o + 8 <= pm.len() {
        let num = le_u32(&pm, o) as i32;
        let size = le_u32(&pm, o + 4) as usize;
        o += 8;
        if num < 0 {
            o += 16;
        } else {
            pages.push((num, addr));
        }
        addr += size;
    }
    let page_addr = |num: i32| pages.iter().find(|p| p.0 == num).map(|p| p.1);

    // bölüm haritası
    let sm_addr = page_addr(section_map_id).ok_or("DWG bölüm haritası bulunamadı.")?;
    let sm = system_page(data, sm_addr, 0x4163_003B)?;
    let ndesc = le_u32(&sm, 0) as usize;
    let mut o = 20;
    let mut descs = vec![];
    for _ in 0..ndesc.min(256) {
        if o + 96 > sm.len() {
            break;
        }
        let size = le_u64(&sm, o);
        let page_count = le_u32(&sm, o + 8) as usize;
        let max_size = le_u32(&sm, o + 12) as usize;
        let compressed = le_u32(&sm, o + 20) == 2;
        let encrypted = le_u32(&sm, o + 28);
        let name_bytes = &sm[o + 32..o + 96];
        let name = String::from_utf8_lossy(name_bytes.split(|b| *b == 0).next().unwrap_or(&[])).to_string();
        o += 96;
        let mut pg = vec![];
        for _ in 0..page_count.min(100_000) {
            if o + 16 > sm.len() {
                break;
            }
            pg.push((le_u32(&sm, o) as i32, le_u32(&sm, o + 4) as usize, le_u64(&sm, o + 8)));
            o += 16;
        }
        descs.push(SectionDesc { size, max_size, compressed, encrypted, name, pages: pg });
    }

    let load = |name: &str| -> Result<Vec<u8>, String> {
        let d = descs.iter().find(|d| d.name == name).ok_or_else(|| format!("DWG bölümü bulunamadı: {}", name))?;
        if d.encrypted == 1 {
            return Err("Bu DWG dosyası parola ile korunuyor; şifreli dosyalar açılamaz.".into());
        }
        let total = d.size as usize;
        if total > 1 << 31 {
            return Err("DWG bölümü çok büyük.".into());
        }
        let mut out = vec![0u8; total];
        for &(num, csize, start) in &d.pages {
            let a = page_addr(num).ok_or("DWG veri sayfası bulunamadı.")?;
            if a + 32 > data.len() {
                return Err("DWG veri sayfası dosya dışında.".into());
            }
            let mask = 0x4164_536Bu32 ^ (a as u32);
            let h = |k: usize| le_u32(data, a + k * 4) ^ mask;
            if h(0) != 0x4163_043B {
                return Err("DWG veri sayfası başlığı geçersiz.".into());
            }
            let comp = h(2) as usize;
            let comp = if comp == 0 { csize } else { comp };
            let body_end = (a + 32 + comp).min(data.len());
            let body = &data[a + 32..body_end];
            let start = start as usize;
            if start >= total {
                continue;
            }
            let want = (total - start).min(d.max_size);
            let chunk = if d.compressed { decompress_r2004(body, d.max_size)? } else { body.to_vec() };
            let n = want.min(chunk.len());
            out[start..start + n].copy_from_slice(&chunk[..n]);
        }
        Ok(out)
    };

    Ok(Sections {
        ver,
        maint,
        codepage,
        classes: load("AcDb:Classes")?,
        handles: load("AcDb:Handles")?,
        objects: load("AcDb:AcDbObjects")?,
    })
}

fn system_page(data: &[u8], addr: usize, kind: u32) -> Result<Vec<u8>, String> {
    if addr + 20 > data.len() {
        return Err("DWG sistem sayfası dosya dışında.".into());
    }
    if le_u32(data, addr) != kind {
        return Err("DWG sistem sayfası türü geçersiz.".into());
    }
    let dsize = le_u32(data, addr + 4) as usize;
    let csize = le_u32(data, addr + 8) as usize;
    let ctype = le_u32(data, addr + 12);
    let end = (addr + 20 + csize).min(data.len());
    let body = &data[addr + 20..end];
    if dsize > 1 << 28 {
        return Err("DWG sistem sayfası çok büyük.".into());
    }
    if ctype == 2 {
        decompress_r2004(body, dsize)
    } else {
        Ok(body.to_vec())
    }
}

/// Nesne haritası: (tutamaç, konum) çiftleri
pub fn read_handle_map(d: &[u8]) -> Vec<(u64, i64)> {
    let mut out = vec![];
    let mut o = 0usize;
    while o + 2 <= d.len() {
        let size = ((d[o] as usize) << 8) | d[o + 1] as usize;
        if size <= 2 {
            break;
        }
        let end = (o + size).min(d.len());
        let mut r = BitReader::at(d, (o + 2) * 8, end * 8);
        let mut h: u64 = 0;
        let mut loc: i64 = 0;
        while r.pos < r.end && !r.overflow {
            h = h.wrapping_add(r.umc());
            loc += r.mc();
            if r.overflow {
                break;
            }
            out.push((h, loc));
        }
        o = end + 2; // CRC
    }
    out
}
