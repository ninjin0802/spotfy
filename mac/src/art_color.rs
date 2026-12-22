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

/// ジャケットの色：ひとつにまとめた色と、Glass のプレーヤーの背景で流す 4 色
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Art { pub main: u32, pub flow: [u32; 4] }

pub const GRAY: Art = Art { main: 0x3A3A3A, flow: [0x3A3A3A; 4] };

/// 目立つ色を 4 つ（色相 12 と、白黒の明暗 2 に分け、広くて鮮やかな順）。足りなければ繰り返す。白い文字が読めるよう、明るさは 0.82 まで
pub fn flow_colors(px: &[[u8; 3]]) -> [u32; 4] {
    // 分けた箱ごとの、重み・画素の数・RGB の合計
    let mut bins = [(0f32, 0f32, [0f32; 3]); 14];
    for p in px {
        let (h, s, v) = hsv(*p);
        let b = &mut bins[if s > 0.2 && v > 0.15 { (h / 30.) as usize % 12 } else if v < 0.5 { 12 } else { 13 }];
        b.0 += 0.2 + s;
        b.1 += 1.;
        for i in 0..3 { b.2[i] += p[i] as f32; }
    }
    let mut found: Vec<_> = bins.into_iter().filter(|b| b.1 > 0.).collect();
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    if found.is_empty() { return GRAY.flow; }
    let colors: Vec<u32> = found.iter().take(4).map(|(_, n, sum)| {
        let (h, s, v) = hsv(sum.map(|x| (x / n) as u8));
        rgb_of(h, (s * 1.15).min(1.), v.min(0.82))
    }).collect();
    std::array::from_fn(|i| colors[i % colors.len()])
}

/// 読めなかった画像は灰色として覚える（覚えないと、描き直すたびに取りに行き直す）
pub fn or_gray(r: anyhow::Result<Art>) -> Art { r.unwrap_or(GRAY) }

/// 画像を読んで 64×64 に縮め、色を出す（裏のスレッドで呼ぶ）
pub fn of_url(url: &str) -> anyhow::Result<Art> {
    let bytes = crate::http::fetch_image(url)?;
    let img = image::load_from_memory(&bytes)?.thumbnail_exact(64, 64).to_rgb8();
    let px: Vec<_> = img.pixels().map(|p| p.0).collect();
    Ok(Art { main: art_color(&px), flow: flow_colors(&px) })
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
    fn flow_colors_cases() {
        let mut px = vec![[220, 30, 30]; 60];
        px.extend(vec![[30, 40, 230]; 40]);
        let c = flow_colors(&px).map(parts);
        assert!(c.iter().any(|(r, _, b)| r > b) && c.iter().any(|(r, _, b)| b > r), "赤と青の両方 {c:?}");
        for px in [vec![], vec![[255, 255, 255]; 9], vec![[255, 240, 0]; 9], vec![[0, 0, 0]; 9]] {
            for (r, g, b) in flow_colors(&px).map(parts) { assert!(r.max(g).max(b) <= 210, "明るさ {r} {g} {b}"); }
        }
    }

    #[test]
    fn art_failure_is_remembered_gray() {
        assert_eq!(or_gray(Err(anyhow::anyhow!("404"))), GRAY);
        let a = Art { main: 0x804020, flow: [1, 2, 3, 4] };
        assert_eq!(or_gray(Ok(a)), a);
    }
}
