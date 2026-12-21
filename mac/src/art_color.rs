// ジャケットの色（Android の Palette の暗く鮮やかな色の代わり）

/// 彩度で重みを付けた平均の色。明るさは 0.42 まで、彩度は 0.75 まで。色のある画素が 3% に満たなければ灰色のまま。画素が無ければ 0x3A3A3A
pub fn art_color(px: &[[u8; 3]]) -> u32 {
    if px.is_empty() { return 0x3A3A3A; }
    let (mut x, mut y, mut sw, mut ss, mut sv, mut vivid, mut plain_v) = (0f32, 0f32, 0f32, 0f32, 0f32, 0f32, 0f32);
    for p in px {
        let (h, s, v) = hsv(*p);
        if s > 0.25 && v > 0.2 { vivid += 1.; }
        plain_v += v;
        // 色の濃い画素ほど重く（暗すぎる画素は色が当てにならないので軽く）
        let w = s * s * v.min(0.5) * 2.;
        x += w * h.to_radians().cos();
        y += w * h.to_radians().sin();
        sw += w;
        ss += w * s;
        sv += w * v;
    }
    let n = px.len() as f32;
    if vivid / n < 0.03 || sw <= f32::EPSILON { return rgb_of(0., 0., (plain_v / n).min(0.42)); }
    rgb_of(y.atan2(x).to_degrees().rem_euclid(360.), (ss / sw).min(0.75), (sv / sw).min(0.42))
}

/// 画像を読んで 64×64 に縮め、色を出す（裏のスレッドで呼ぶ）
/// 読めなかった画像は灰色として覚える（覚えないと、描き直すたびに取りに行き直す）
pub fn or_gray(r: anyhow::Result<u32>) -> u32 { r.unwrap_or(0x3A3A3A) }

pub fn of_url(url: &str) -> anyhow::Result<u32> {
    let bytes = crate::http::fetch_image(url)?;
    let img = image::load_from_memory(&bytes)?.thumbnail_exact(64, 64).to_rgb8();
    Ok(art_color(&img.pixels().map(|p| p.0).collect::<Vec<_>>()))
}

fn hsv([r, g, b]: [u8; 3]) -> (f32, f32, f32) {
    let (r, g, b) = (r as f32 / 255., g as f32 / 255., b as f32 / 255.);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = if d == 0. { 0. } else if max == r { 60. * ((g - b) / d).rem_euclid(6.) } else if max == g { 60. * ((b - r) / d + 2.) } else { 60. * ((r - g) / d + 4.) };
    (h, if max == 0. { 0. } else { d / max }, max)
}

fn rgb_of(h: f32, s: f32, v: f32) -> u32 {
    let c = v * s;
    let x = c * (1. - ((h / 60.).rem_euclid(2.) - 1.).abs());
    let (r, g, b) = match (h / 60.) as u32 { 0 => (c, x, 0.), 1 => (x, c, 0.), 2 => (0., c, x), 3 => (0., x, c), 4 => (x, 0., c), _ => (c, 0., x) };
    let m = v - c;
    let to = |f: f32| ((f + m) * 255.).round().clamp(0., 255.) as u32;
    to(r) << 16 | to(g) << 8 | to(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(c: u32) -> (u8, u8, u8) { ((c >> 16) as u8, (c >> 8) as u8, c as u8) }

    #[test]
    fn art_color_red() {
        let (r, g, b) = parts(art_color(&vec![[230, 20, 30]; 50]));
        assert!(r > g && r > b, "{r} {g} {b}");
        assert!(r.max(g).max(b) as f32 / 255. <= 0.43, "明るさ {r}");
    }

    #[test]
    fn art_color_mostly_white_takes_the_accent() {
        // 白地に 1 割のピンク（ジャケットによくある）。灰色にせずピンク寄りにする
        let mut px = vec![[250, 250, 250]; 90];
        px.extend(vec![[240, 110, 170]; 10]);
        let (r, g, b) = parts(art_color(&px));
        assert!(r > g && b > g, "{r} {g} {b}");
    }

    #[test]
    fn art_color_gray_and_fallback() {
        let (r, g, b) = parts(art_color(&vec![[200, 200, 200]; 10]));
        assert!(r == g && g == b && r as f32 / 255. <= 0.43, "{r} {g} {b}");
        assert_eq!(art_color(&[]), 0x3A3A3A);
    }

    #[test]
    fn art_failure_is_remembered_gray() {
        assert_eq!(or_gray(Err(anyhow::anyhow!("404"))), 0x3A3A3A);
        assert_eq!(or_gray(Ok(0x804020)), 0x804020);
    }
}
