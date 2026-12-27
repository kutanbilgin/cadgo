//! AutoCAD Renk İndeksi (ACI). Renkler 0xAARRGGBB; FOREGROUND = ACI 7.

pub const FOREGROUND: u32 = 0x0100_0007;
pub const BY_BLOCK: i32 = 0;
pub const BY_LAYER: i32 = 256;

fn hsv(h: f64, s: f64, v: f64) -> u32 {
    let c = v * s;
    let hp = h / 60.0;
    let x = c * (1.0 - ((hp % 2.0) - 1.0).abs());
    let (r, g, b) = match hp as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    let ch = |z: f64| (((z + m) * 255.0 + 1e-9).floor() as i64).clamp(0, 255) as u32;
    0xFF00_0000 | (ch(r) << 16) | (ch(g) << 8) | ch(b)
}

pub fn aci_to_argb(aci: i32) -> u32 {
    let i = aci.unsigned_abs() as usize;
    const BASE: [u32; 10] = [
        0xFF000000, 0xFFFF0000, 0xFFFFFF00, 0xFF00FF00, 0xFF00FFFF, 0xFF0000FF, 0xFFFF00FF, FOREGROUND, 0xFF808080,
        0xFFC0C0C0,
    ];
    match i {
        0 => FOREGROUND,
        1..=9 => BASE[i],
        10..=249 => {
            let hue = ((i - 10) / 10) as f64 * 15.0;
            let shade = i % 10;
            let sat = if shade % 2 == 0 { 1.0 } else { 0.5 };
            const VALS: [f64; 10] = [1.0, 1.0, 0.65, 0.65, 0.5, 0.5, 0.3, 0.3, 0.15, 0.15];
            hsv(hue, sat, VALS[shade])
        }
        250..=255 => {
            const G: [u32; 6] = [0x33, 0x50, 0x69, 0x82, 0xBE, 0xFF];
            let g = G[i - 250];
            0xFF00_0000 | (g << 16) | (g << 8) | g
        }
        _ => FOREGROUND,
    }
}

pub fn true_color_to_argb(rgb: u32) -> u32 {
    0xFF00_0000 | (rgb & 0xFF_FFFF)
}

/// Gerçek renge en yakın ACI (DXF/DWG yazarken yedek olarak)
pub fn nearest_aci(argb: u32) -> i32 {
    if argb == FOREGROUND {
        return 7;
    }
    let (r, g, b) = ((argb >> 16) & 255, (argb >> 8) & 255, argb & 255);
    let mut best = 7;
    let mut bd = u32::MAX;
    for i in 1..=255 {
        let c = aci_to_argb(i);
        if c == FOREGROUND {
            continue;
        }
        let (cr, cg, cb) = ((c >> 16) & 255, (c >> 8) & 255, c & 255);
        let d = (r as i32 - cr as i32).pow(2) as u32 + (g as i32 - cg as i32).pow(2) as u32 + (b as i32 - cb as i32).pow(2) as u32;
        if d < bd {
            bd = d;
            best = i;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table() {
        assert_eq!(aci_to_argb(1), 0xFFFF0000);
        assert_eq!(aci_to_argb(11), 0xFFFF7F7F);
        assert_eq!(aci_to_argb(12), 0xFFA50000);
        assert_eq!(aci_to_argb(13), 0xFFA55252);
        assert_eq!(aci_to_argb(250), 0xFF333333);
        assert_eq!(aci_to_argb(7), FOREGROUND);
        assert_eq!(nearest_aci(0xFFFF0000), 1);
    }
}
