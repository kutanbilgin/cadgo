//! DWG bit düzeyinde veri okuyucu (Open Design Specification for .dwg files).
//!
//! Okuma sınırı aşılırsa 0 döner ve `overflow` işaretlenir; çağıran taraf
//! nesneyi sonunda kontrol edip atar. Böylece bozuk bir nesne tüm
//! dosyanın okunmasını engellemez.

use crate::geom::{V2, V3};

#[derive(Clone)]
pub struct BitReader<'a> {
    pub data: &'a [u8],
    pub pos: usize,
    pub end: usize,
    pub overflow: bool,
}

impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        BitReader { data, pos: 0, end: data.len() * 8, overflow: false }
    }

    pub fn at(data: &'a [u8], bit: usize, end_bit: usize) -> Self {
        BitReader { data, pos: bit, end: end_bit.min(data.len() * 8), overflow: false }
    }

    #[inline]
    pub fn b(&mut self) -> bool {
        if self.pos >= self.end {
            self.overflow = true;
            return false;
        }
        let byte = self.data[self.pos >> 3];
        let v = (byte >> (7 - (self.pos & 7))) & 1;
        self.pos += 1;
        v != 0
    }

    pub fn bits(&mut self, n: u32) -> u64 {
        let mut v = 0u64;
        for _ in 0..n {
            v = (v << 1) | self.b() as u64;
        }
        v
    }

    pub fn bb(&mut self) -> u8 {
        self.bits(2) as u8
    }

    pub fn rc(&mut self) -> u8 {
        if self.pos & 7 == 0 {
            if self.pos + 8 > self.end {
                self.overflow = true;
                self.pos = self.end;
                return 0;
            }
            let v = self.data[self.pos >> 3];
            self.pos += 8;
            return v;
        }
        self.bits(8) as u8
    }

    pub fn rs(&mut self) -> u16 {
        let a = self.rc() as u16;
        let b = self.rc() as u16;
        a | (b << 8)
    }

    pub fn rl(&mut self) -> u32 {
        let a = self.rs() as u32;
        let b = self.rs() as u32;
        a | (b << 16)
    }

    pub fn rd(&mut self) -> f64 {
        let mut b = [0u8; 8];
        for v in b.iter_mut() {
            *v = self.rc();
        }
        f64::from_le_bytes(b)
    }

    pub fn bs(&mut self) -> u16 {
        match self.bb() {
            0 => self.rs(),
            1 => self.rc() as u16,
            2 => 0,
            _ => 256,
        }
    }

    pub fn bl(&mut self) -> u32 {
        match self.bb() {
            0 => self.rl(),
            1 => self.rc() as u32,
            _ => 0,
        }
    }

    pub fn bll(&mut self) -> u64 {
        let n = self.bits(3);
        let mut v = 0u64;
        for i in 0..n {
            v |= (self.rc() as u64) << (8 * i);
        }
        v
    }

    pub fn bd(&mut self) -> f64 {
        match self.bb() {
            0 => self.rd(),
            1 => 1.0,
            2 => 0.0,
            _ => {
                self.overflow = true;
                0.0
            }
        }
    }

    /// Varsayılanlı çift (DD)
    pub fn dd(&mut self, def: f64) -> f64 {
        match self.bb() {
            0 => def,
            1 => {
                let mut b = def.to_le_bytes();
                for i in 0..4 {
                    b[i] = self.rc();
                }
                f64::from_le_bytes(b)
            }
            2 => {
                let mut b = def.to_le_bytes();
                b[4] = self.rc();
                b[5] = self.rc();
                for i in 0..4 {
                    b[i] = self.rc();
                }
                f64::from_le_bytes(b)
            }
            _ => self.rd(),
        }
    }

    pub fn bd3(&mut self) -> V3 {
        V3::new(self.bd(), self.bd(), self.bd())
    }

    pub fn rd2(&mut self) -> V2 {
        V2::new(self.rd(), self.rd())
    }

    pub fn rd3(&mut self) -> V3 {
        V3::new(self.rd(), self.rd(), self.rd())
    }

    pub fn bd2(&mut self) -> V2 {
        V2::new(self.bd(), self.bd())
    }

    pub fn dd2(&mut self, d: V2) -> V2 {
        let x = self.dd(d.x);
        let y = self.dd(d.y);
        V2::new(x, y)
    }

    pub fn dd3(&mut self, d: V3) -> V3 {
        let x = self.dd(d.x);
        let y = self.dd(d.y);
        let z = self.dd(d.z);
        V3::new(x, y, z)
    }

    /// Kalınlık (R2000+)
    pub fn bt(&mut self) -> f64 {
        if self.b() {
            0.0
        } else {
            self.bd()
        }
    }

    /// Ekstrüzyon (R2000+)
    pub fn be(&mut self) -> V3 {
        if self.b() {
            V3::new(0.0, 0.0, 1.0)
        } else {
            self.bd3()
        }
    }

    /// İşaretsiz modüler karakter
    pub fn umc(&mut self) -> u64 {
        let mut v = 0u64;
        let mut shift = 0;
        loop {
            let b = self.rc();
            if shift < 63 {
                v |= ((b & 0x7F) as u64) << shift;
            }
            shift += 7;
            if b & 0x80 == 0 || self.overflow || shift > 70 {
                break;
            }
        }
        v
    }

    /// İşaretli modüler karakter
    pub fn mc(&mut self) -> i64 {
        let mut v: i64 = 0;
        let mut shift = 0;
        loop {
            let b = self.rc();
            if b & 0x80 != 0 {
                if shift < 63 {
                    v |= ((b & 0x7F) as i64) << shift;
                }
                shift += 7;
                if self.overflow || shift > 70 {
                    return 0;
                }
            } else {
                if shift < 63 {
                    v |= ((b & 0x3F) as i64) << shift;
                }
                if b & 0x40 != 0 {
                    v = -v;
                }
                return v;
            }
        }
    }

    /// Modüler short
    pub fn ms(&mut self) -> u64 {
        let mut v = 0u64;
        let mut shift = 0;
        loop {
            let w = self.rs();
            v |= ((w & 0x7FFF) as u64) << shift;
            shift += 15;
            if w & 0x8000 == 0 || self.overflow || shift > 60 {
                break;
            }
        }
        v
    }

    /// Tutamaç referansı: (kod, değer)
    pub fn h(&mut self) -> (u8, u64) {
        let code = self.bits(4) as u8;
        let n = self.bits(4);
        let mut v = 0u64;
        for _ in 0..n {
            v = (v << 8) | self.rc() as u64;
        }
        (code, v)
    }

    /// Mutlak tutamaç (göreli kodlar `refh`'ye göre çözülür)
    pub fn href(&mut self, refh: u64) -> u64 {
        let (code, v) = self.h();
        match code {
            6 => refh.wrapping_add(1),
            8 => refh.wrapping_sub(1),
            0xA => refh.wrapping_add(v),
            0xC => refh.wrapping_sub(v),
            _ => v,
        }
    }

    /// R2010+ nesne türü
    pub fn ot(&mut self) -> u16 {
        match self.bb() {
            0 => self.rc() as u16,
            1 => self.rc() as u16 + 0x1F0,
            _ => self.rs(),
        }
    }

    pub fn skip_bytes(&mut self, n: usize) {
        let bits = n.saturating_mul(8);
        if self.pos + bits > self.end {
            self.pos = self.end;
            self.overflow = true;
        } else {
            self.pos += bits;
        }
    }

    pub fn skip_sentinel(&mut self) {
        self.skip_bytes(16);
    }

    /// 8 bitlik (kod sayfası) metin
    pub fn tv_raw(&mut self) -> Vec<u8> {
        let n = self.bs() as usize;
        if n * 8 > self.end.saturating_sub(self.pos) {
            self.overflow = true;
            return vec![];
        }
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            v.push(self.rc());
        }
        while v.last() == Some(&0) {
            v.pop();
        }
        v
    }

    /// UTF-16 metin (R2007+)
    pub fn tu(&mut self) -> String {
        let n = self.bs() as usize;
        if n * 16 > self.end.saturating_sub(self.pos) {
            self.overflow = true;
            return String::new();
        }
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            v.push(self.rs());
        }
        while v.last() == Some(&0) {
            v.pop();
        }
        String::from_utf16_lossy(&v)
    }

    pub fn remaining(&self) -> usize {
        self.end.saturating_sub(self.pos)
    }
}

// ------------------------------------------------- bayt düzeyi yardımcılar

pub fn le_u16(d: &[u8], o: usize) -> u16 {
    if o + 2 > d.len() {
        return 0;
    }
    u16::from_le_bytes([d[o], d[o + 1]])
}

pub fn le_u32(d: &[u8], o: usize) -> u32 {
    if o + 4 > d.len() {
        return 0;
    }
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

pub fn le_u64(d: &[u8], o: usize) -> u64 {
    if o + 8 > d.len() {
        return 0;
    }
    let mut b = [0u8; 8];
    b.copy_from_slice(&d[o..o + 8]);
    u64::from_le_bytes(b)
}

/// R2004+ sıkıştırma çözücü (LZ77 türevi)
pub fn decompress_r2004(src: &[u8], out_size: usize) -> Result<Vec<u8>, String> {
    let mut dst: Vec<u8> = Vec::with_capacity(out_size);
    let mut i = 0usize;
    let n = src.len();
    let next = |i: &mut usize| -> Result<u8, String> {
        if *i >= n {
            return Err("sıkıştırılmış veri beklenenden kısa".into());
        }
        let v = src[*i];
        *i += 1;
        Ok(v)
    };
    fn literal_length(op: u8, i: &mut usize, src: &[u8]) -> Result<usize, String> {
        let mut len = (op & 0x0F) as usize;
        if len == 0 {
            loop {
                if *i >= src.len() {
                    return Err("bozuk sıkıştırma".into());
                }
                let b = src[*i];
                *i += 1;
                if b == 0 {
                    len += 0xFF;
                } else {
                    len += 0x0F + b as usize;
                    break;
                }
            }
        }
        Ok(len + 3)
    }
    fn long_count(i: &mut usize, src: &[u8]) -> Result<usize, String> {
        let mut v = 0usize;
        loop {
            if *i >= src.len() {
                return Err("bozuk sıkıştırma".into());
            }
            let b = src[*i];
            *i += 1;
            if b == 0 {
                v += 0xFF;
            } else {
                return Ok(v + b as usize);
            }
        }
    }
    let copy_lit = |dst: &mut Vec<u8>, i: &mut usize, len: usize| -> Result<(), String> {
        if *i + len > n {
            return Err("bozuk sıkıştırma (değişmez)".into());
        }
        dst.extend_from_slice(&src[*i..*i + len]);
        *i += len;
        Ok(())
    };

    let mut op = next(&mut i)?;
    if op & 0xF0 == 0 {
        let l = literal_length(op, &mut i, src)?;
        copy_lit(&mut dst, &mut i, l)?;
        op = next(&mut i)?;
    }
    loop {
        let (comp_bytes, comp_offset, mut lit);
        match op {
            0x10 => {
                comp_bytes = long_count(&mut i, src)? + 9;
                let a = next(&mut i)?;
                let b = next(&mut i)?;
                comp_offset = ((a as usize) >> 2 | (b as usize) << 6) + 0x3FFF;
                lit = (a & 3) as usize;
            }
            0x11 => break,
            0x12..=0x1F => {
                comp_bytes = (op & 0x0F) as usize + 2;
                let a = next(&mut i)?;
                let b = next(&mut i)?;
                comp_offset = ((a as usize) >> 2 | (b as usize) << 6) + 0x3FFF;
                lit = (a & 3) as usize;
            }
            0x20 => {
                comp_bytes = long_count(&mut i, src)? + 0x21;
                let a = next(&mut i)?;
                let b = next(&mut i)?;
                comp_offset = (a as usize) >> 2 | (b as usize) << 6;
                lit = (a & 3) as usize;
            }
            0x21..=0x3F => {
                comp_bytes = op as usize - 0x1E;
                let a = next(&mut i)?;
                let b = next(&mut i)?;
                comp_offset = (a as usize) >> 2 | (b as usize) << 6;
                lit = (a & 3) as usize;
            }
            0x40..=0xFF => {
                comp_bytes = ((op & 0xF0) >> 4) as usize - 1;
                let b = next(&mut i)?;
                comp_offset = (b as usize) << 2 | ((op & 0x0C) >> 2) as usize;
                lit = (op & 3) as usize;
            }
            _ => return Err(format!("bilinmeyen sıkıştırma kodu {:#x}", op)),
        }
        // geri başvuru kopyası
        let start = dst.len().checked_sub(comp_offset + 1).ok_or("bozuk sıkıştırma (uzaklık)")?;
        for k in 0..comp_bytes {
            let v = dst[start + k];
            dst.push(v);
        }
        if lit == 0 {
            if i >= n {
                break;
            }
            op = next(&mut i)?;
            if op & 0xF0 == 0 {
                lit = literal_length(op, &mut i, src)?;
                copy_lit(&mut dst, &mut i, lit)?;
                if i >= n {
                    break;
                }
                op = next(&mut i)?;
            }
        } else {
            copy_lit(&mut dst, &mut i, lit)?;
            if i >= n {
                break;
            }
            op = next(&mut i)?;
        }
        if dst.len() > out_size.max(1) * 2 + 1024 {
            return Err("sıkıştırma çıktısı beklenenden büyük".into());
        }
    }
    dst.resize(out_size, 0);
    Ok(dst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitshort_codes() {
        // 10 -> 0, 11 -> 256, 01 + 0x05 -> 5
        let data = [0b1011_0100, 0b0001_0100];
        let mut r = BitReader::new(&data);
        assert_eq!(r.bs(), 0);
        assert_eq!(r.bs(), 256);
        assert_eq!(r.bs(), 5);
    }

    #[test]
    fn modular_char() {
        // 0x82 0x24 -> 2 + (0x24 << 7) = 4610 ; signed form
        let data = [0x82, 0x24];
        let mut r = BitReader::new(&data);
        assert_eq!(r.umc(), 2 + (0x24 << 7));
        let data = [0x45];
        let mut r = BitReader::new(&data);
        assert_eq!(r.mc(), -5);
    }

    #[test]
    fn handle_ref() {
        // kod 5, 1 bayt, 0x1A
        let data = [0x51, 0x1A];
        let mut r = BitReader::new(&data);
        assert_eq!(r.h(), (5, 0x1A));
    }
}
