pub fn lin(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

pub fn unlin(v: f32) -> f32 {
    if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1. / 2.4) - 0.055 }
}

pub fn luminance(rgb: u32) -> f32 {
    let ch = |s: u32| lin(((rgb >> s) & 0xff) as f32 / 255.);
    0.2126 * ch(16) + 0.7152 * ch(8) + 0.0722 * ch(0)
}

pub fn lab_shift(rgb: u32, d: f32) -> u32 {
    let ch = |s: u32| lin(((rgb >> s) & 0xff) as f32 / 255.);
    let (r, g, b) = (ch(16), ch(8), ch(0));
    let x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047;
    let y = 0.2126729 * r + 0.7151522 * g + 0.072175 * b;
    let zz = (0.0193339 * r + 0.119192 * g + 0.9503041 * b) / 1.08883;
    let f = |t: f32| if t > 0.008856452 { t.cbrt() } else { t / 0.12841855 + 0.137_931_03 };
    let (fx, fy, fz) = (f(x), f(y), f(zz));
    let (l, a, bb) = (116. * fy - 16. + d, 500. * (fx - fy), 200. * (fy - fz));
    let fy = (l + 16.) / 116.;
    let inv = |t: f32| if t > 0.206_896_55 { t * t * t } else { 0.12841855 * (t - 0.137_931_03) };
    let (x, y, zz) = (0.95047 * inv(fy + a / 500.), inv(fy), 1.08883 * inv(fy - bb / 200.));
    let r = 3.2404542 * x - 1.5371385 * y - 0.4985314 * zz;
    let g = -0.969266 * x + 1.8760108 * y + 0.041556 * zz;
    let b = 0.0556434 * x - 0.2040259 * y + 1.0572252 * zz;
    let q = |v: f32| (unlin(v).clamp(0., 1.) * 255.).round() as u32;
    (q(r) << 16) | (q(g) << 8) | q(b)
}
