//! Kod sayfaları, CAD kaçış kodları ve MTEXT biçim temizleme.

const CP1252_HIGH: [u16; 32] = [
    0x20AC, 0xFFFD, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0xFFFD,
    0x017D, 0xFFFD, 0xFFFD, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A,
    0x0153, 0xFFFD, 0x017E, 0x0178,
];

const CP1251_HIGH: [u16; 64] = [
    0x0402, 0x0403, 0x201A, 0x0453, 0x201E, 0x2026, 0x2020, 0x2021, 0x20AC, 0x2030, 0x0409, 0x2039, 0x040A, 0x040C,
    0x040B, 0x040F, 0x0452, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0xFFFD, 0x2122, 0x0459, 0x203A,
    0x045A, 0x045C, 0x045B, 0x045F, 0x00A0, 0x040E, 0x045E, 0x0408, 0x00A4, 0x0490, 0x00A6, 0x00A7, 0x0401, 0x00A9,
    0x0404, 0x00AB, 0x00AC, 0x00AD, 0x00AE, 0x0407, 0x00B0, 0x00B1, 0x0406, 0x0456, 0x0491, 0x00B5, 0x00B6, 0x00B7,
    0x0451, 0x2116, 0x0454, 0x00BB, 0x0458, 0x0405, 0x0455, 0x0457,
];

pub fn codepage_number(name: &str) -> u32 {
    let digits: String = name.chars().filter(|c| c.is_ascii_digit()).collect();
    digits.parse().unwrap_or(1252)
}

fn table(cp: u32) -> [u16; 256] {
    let mut t = [0u16; 256];
    for (i, v) in t.iter_mut().enumerate() {
        *v = i as u16;
    }
    match cp {
        1251 => {
            for i in 0..64 {
                t[0x80 + i] = CP1251_HIGH[i];
            }
            for i in 0xC0..=0xFF {
                t[i] = 0x0410 + (i as u16 - 0xC0);
            }
        }
        1254 => {
            for i in 0..32 {
                t[0x80 + i] = CP1252_HIGH[i];
            }
            t[0x8E] = 0xFFFD;
            t[0x9E] = 0xFFFD;
            t[0xD0] = 0x011E;
            t[0xDD] = 0x0130;
            t[0xDE] = 0x015E;
            t[0xF0] = 0x011F;
            t[0xFD] = 0x0131;
            t[0xFE] = 0x015F;
        }
        _ => {
            for i in 0..32 {
                t[0x80 + i] = CP1252_HIGH[i];
            }
        }
    }
    t
}

pub fn decode_ansi(bytes: &[u8], codepage: &str) -> String {
    let t = table(codepage_number(codepage));
    let v: Vec<u16> = bytes.iter().map(|b| t[*b as usize]).collect();
    String::from_utf16_lossy(&v)
}

/// Önce UTF-8 dener, olmazsa kod sayfası.
pub fn decode_smart(bytes: &[u8], codepage: &str) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => decode_ansi(bytes, codepage),
    }
}

/// \U+XXXX, \M+NXXXX ve %%d gibi kodları çözer.
pub fn decode_cad_escapes(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 6 < chars.len() + 1 && i + 2 < chars.len() && (chars[i + 1] == 'U' || chars[i + 1] == 'u') && chars[i + 2] == '+' {
            if i + 7 <= chars.len() {
                let hex: String = chars[i + 3..i + 7].iter().collect();
                if let Ok(v) = u32::from_str_radix(&hex, 16) {
                    if let Some(ch) = char::from_u32(v) {
                        out.push(ch);
                        i += 7;
                        continue;
                    }
                }
            }
        }
        if c == '\\' && i + 8 <= chars.len() && (chars[i + 1] == 'M' || chars[i + 1] == 'm') && chars[i + 2] == '+' {
            let hex: String = chars[i + 4..i + 8].iter().collect();
            if let Ok(v) = u32::from_str_radix(&hex, 16) {
                if let Some(ch) = char::from_u32(v) {
                    out.push(ch);
                    i += 8;
                    continue;
                }
            }
        }
        if c == '%' && i + 2 < chars.len() && chars[i + 1] == '%' {
            let n = chars[i + 2];
            match n.to_ascii_lowercase() {
                'd' => {
                    out.push('°');
                    i += 3;
                    continue;
                }
                'p' => {
                    out.push('±');
                    i += 3;
                    continue;
                }
                'c' => {
                    out.push('Ø');
                    i += 3;
                    continue;
                }
                '%' => {
                    out.push('%');
                    i += 3;
                    continue;
                }
                'u' | 'o' => {
                    i += 3;
                    continue;
                }
                d if d.is_ascii_digit() && i + 4 < chars.len() + 0 => {
                    let code: String = chars[i + 2..(i + 5).min(chars.len())].iter().collect();
                    if code.len() == 3 {
                        if let Ok(v) = code.parse::<u32>() {
                            if let Some(ch) = char::from_u32(v) {
                                out.push(ch);
                            }
                            i += 5;
                            continue;
                        }
                    }
                }
                _ => {}
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Unicode olmayan karakterleri \U+XXXX olarak kaçışlar (DXF yazımı için).
pub fn encode_cad_escapes(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let v = c as u32;
        if v < 0x80 {
            out.push(c);
        } else if v <= 0xFFFF {
            out.push_str(&format!("\\U+{:04X}", v));
        } else {
            out.push('?');
        }
    }
    out
}

/// MTEXT biçim kodlarını düz metne çevirir.
pub fn mtext_to_plain(raw: &str) -> String {
    let s: Vec<char> = decode_cad_escapes(raw).chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let find_semi = |from: usize| s[from..].iter().position(|c| *c == ';').map(|p| p + from);
    while i < s.len() {
        let ch = s[i];
        if ch == '\\' && i + 1 < s.len() {
            let c = s[i + 1];
            match c {
                'P' | 'X' => {
                    out.push('\n');
                    i += 2;
                }
                '~' => {
                    out.push('\u{00A0}');
                    i += 2;
                }
                '\\' | '{' | '}' => {
                    out.push(c);
                    i += 2;
                }
                'L' | 'l' | 'O' | 'o' | 'K' | 'k' => i += 2,
                'S' => match find_semi(i + 2) {
                    Some(end) => {
                        let body: String = s[i + 2..end].iter().collect();
                        let parts: Vec<&str> = body.split(|c| c == '^' || c == '/' || c == '#').collect();
                        if parts.len() == 2 {
                            let (a, b) = (parts[0].trim(), parts[1].trim());
                            if b.is_empty() {
                                out.push_str(a);
                            } else if a.is_empty() {
                                out.push_str(b);
                            } else {
                                out.push_str(&format!("{}/{}", a, b));
                            }
                        } else {
                            out.push_str(&body);
                        }
                        i = end + 1;
                    }
                    None => i += 2,
                },
                'f' | 'F' | 'H' | 'h' | 'C' | 'c' | 'T' | 't' | 'Q' | 'q' | 'W' | 'w' | 'A' | 'a' | 'p' => {
                    i = find_semi(i + 2).map(|e| e + 1).unwrap_or(s.len());
                }
                _ => i += 1,
            }
            continue;
        }
        if ch == '{' || ch == '}' {
            i += 1;
            continue;
        }
        out.push(ch);
        i += 1;
    }
    out
}

/// Düz metni MTEXT içeriğine çevirir (satır sonları \P).
pub fn plain_to_mtext(s: &str) -> String {
    s.replace('\\', "\\\\").replace('{', "\\{").replace('}', "\\}").replace('\n', "\\P")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cp1254() {
        assert_eq!(decode_ansi(&[0xD0, 0xDD, 0xDE, 0xF0, 0xFD, 0xFE], "ANSI_1254"), "ĞİŞğış");
    }
    #[test]
    fn escapes() {
        assert_eq!(decode_cad_escapes("%%c50 %%d %%p0.1"), "Ø50 ° ±0.1");
        assert_eq!(decode_cad_escapes("\\U+011Fa"), "ğa");
        assert_eq!(encode_cad_escapes("ğa"), "\\U+011Fa");
    }
    #[test]
    fn mtext() {
        assert_eq!(mtext_to_plain("{\\fArial|b1;Kalın}\\PSatır 2 \\S1/2;"), "Kalın\nSatır 2 1/2");
        assert_eq!(mtext_to_plain("\\C1;Kırmızı\\~metin"), "Kırmızı\u{00A0}metin");
        assert_eq!(mtext_to_plain(&plain_to_mtext("a\nb{c}")), "a\nb{c}");
    }
}
