// 画像。gpui の img() は画面の外の分まで元の大きさで読み、読んだものを終わるまで持ち続ける。
// ここでは見えそうな所だけ、出す大きさに縮めて読む。持つ量に上限を付けて、しばらく出していないものから捨てる
use gpui::{App, Bounds, Canvas, Corners, Global, ObjectFit, Pixels, RenderImage, SharedString, Task, Window, canvas, px};
use std::collections::HashMap;
use std::sync::Arc;

/// 広げた画像を持つ量の上限（同じだけ GPU にも載るので、使うメモリは 2 倍）
const CAP: usize = 16 * 1024 * 1024;
/// 見える所からこれだけ外側まで、先に読んでおく
const AHEAD: f32 = 150.;
/// 縮める先の、短い辺の画素数。窓の大きさを変えるたびに読み直さないよう、段にする。
/// gpui は 1024×1024 の面に詰めて GPU に置くので、隙間なく並ぶ大きさにする（640 だと 1 枚で 1 面を使う）
const STEPS: [u32; 4] = [102, 204, 341, 512];

/// 出す大きさ（画素）に足りる段。どれも足りなければ None（縮めない）
fn step(need: f32) -> Option<u32> { STEPS.into_iter().find(|&s| need <= s as f32) }

/// 短い辺が side になるまで縮める。もともと小さければそのまま
fn shrink(img: image::DynamicImage, side: Option<u32>) -> image::DynamicImage {
    let short = img.width().min(img.height());
    let Some(side) = side.filter(|&s| s < short) else { return img };
    let to = |n: u32| (n as f32 * side as f32 / short as f32).round() as u32;
    img.resize_exact(to(img.width()), to(img.height()), image::imageops::FilterType::Triangle)
}

/// 読んで、縮めて、gpui の形（BGRA）にする（裏のスレッドで呼ぶ）
fn fetch(url: &str, side: Option<u32>) -> anyhow::Result<Arc<RenderImage>> {
    let mut img = shrink(image::load_from_memory(&crate::http::fetch_image(url)?)?, side).into_rgba8();
    for p in img.pixels_mut() { p.0.swap(0, 2); }
    Ok(Arc::new(RenderImage::new(vec![image::Frame::new(img)])))
}

/// Loading は、捨てると読むのをやめる
enum Pic { Loading { _task: Task<()> }, Ready(Arc<RenderImage>), Failed }

type Key = (SharedString, Option<u32>);

/// 画像と、最後に出した回
#[derive(Default)]
struct Pics { frame: u64, items: HashMap<Key, (Pic, u64)> }
impl Global for Pics {}

fn bytes(i: &RenderImage) -> usize { (0..i.frame_count()).filter_map(|n| i.as_bytes(n)).map(<[u8]>::len).sum() }

/// 上限に収まるまで捨てるものの番号。items は（最後に出した回, 大きさ）。直前の回に出したものは、上限を超えていても残す
fn victims(items: &[(u64, usize)], last: u64, cap: usize) -> Vec<usize> {
    let mut total: usize = items.iter().map(|i| i.1).sum();
    let mut old: Vec<usize> = (0..items.len()).filter(|&i| items[i].0 < last).collect();
    old.sort_by_key(|&i| items[i].0);
    old.into_iter().take_while(|&i| { let over = total > cap; if over { total -= items[i].1; } over }).collect()
}

/// 画面を描き直すたびに呼ぶ
pub fn next_frame(window: &mut Window, cx: &mut App) {
    let pics = cx.default_global::<Pics>();
    let last = pics.frame;
    pics.frame += 1;
    // 読み中・読めなかったものは、画面から外れたらやめて、次に出すときに読み直す
    pics.items.retain(|_, (p, used)| *used >= last || matches!(p, Pic::Ready(_)));
    let ready: Vec<(Key, u64, Arc<RenderImage>)> = pics.items.iter().filter_map(|(k, (p, used))| match p { Pic::Ready(i) => Some((k.clone(), *used, i.clone())), _ => None }).collect();
    let sizes: Vec<(u64, usize)> = ready.iter().map(|(_, used, i)| (*used, bytes(i))).collect();
    for n in victims(&sizes, last, CAP) {
        cx.default_global::<Pics>().items.remove(&ready[n].0);
        cx.drop_image(ready[n].2.clone(), Some(window));
    }
}

/// 読めなかったものを忘れて、次に描くときに読み直す（橋の準備ができた＝つながったとき）
pub fn forget_failed(cx: &mut App) { cx.default_global::<Pics>().items.retain(|_, (p, _)| !matches!(p, Pic::Failed)); }

/// 出したい大きさがまだ無いあいだ、代わりに出すもの（同じ画像の、いちばん大きいもの）
fn stand_in(items: &mut HashMap<Key, (Pic, u64)>, url: &str, frame: u64) -> Option<Arc<RenderImage>> {
    let same = items.iter_mut().filter(|((u, _), _)| u.as_ref() == url);
    let (image, used) = same.filter_map(|(_, (p, used))| match p { Pic::Ready(i) => Some((i.clone(), used)), _ => None }).max_by_key(|(i, _)| i.size(0).width)?;
    *used = frame;
    Some(image)
}

fn load(key: Key, cx: &mut App) -> Option<Arc<RenderImage>> {
    let pics = cx.default_global::<Pics>();
    let frame = pics.frame;
    if let Some((p, used)) = pics.items.get_mut(&key) {
        *used = frame;
        return match p { Pic::Ready(i) => Some(i.clone()), _ => stand_in(&mut pics.items, &key.0, frame) };
    }
    let (url, side) = key.clone();
    let got = cx.background_executor().spawn(async move { fetch(&url, side) });
    let k = key.clone();
    let task = cx.spawn(async move |cx| {
        let pic = got.await.map_or(Pic::Failed, Pic::Ready);
        cx.update(|cx| {
            if let Some(item) = cx.default_global::<Pics>().items.get_mut(&k) { item.0 = pic; }
            cx.refresh_windows();
        });
    });
    let items = &mut cx.default_global::<Pics>().items;
    let now = stand_in(items, &key.0, frame);
    items.insert(key, (Pic::Loading { _task: task }, frame));
    now
}

/// 見えそうか。mask は切り抜きの枠、view は窓
fn near(mask: Bounds<Pixels>, view: Bounds<Pixels>, b: Bounds<Pixels>) -> bool {
    // 窓の外の棚では mask が 1 点につぶれるので、窓とも比べる
    mask.dilate(px(AHEAD)).intersects(&b) && view.dilate(px(AHEAD)).intersects(&b)
}

/// 枠いっぱいに切り抜いて出す画像。大きさは呼ぶ側が付ける。読めるまで・読めないときは何も描かない
pub fn pic(url: &str, corners: impl Into<Corners<Pixels>>) -> Canvas<Option<Arc<RenderImage>>> {
    let (url, corners) = (SharedString::from(url.to_string()), corners.into());
    canvas(
        move |b, window, cx| {
            let view = Bounds { origin: Default::default(), size: window.viewport_size() };
            if url.is_empty() || b.is_empty() || !near(window.content_mask().bounds, view, b) { return None; }
            load((url, step(f32::from(b.size.width.max(b.size.height)) * window.scale_factor())), cx)
        },
        move |b, image, window, _| {
            let Some(image) = image else { return };
            let full = ObjectFit::Cover.get_bounds(b, image.size(0));
            let _ = window.paint_image(b, full, corners.clamp_radii_for_quad_size(b.size), image, 0, false);
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_oldest_until_it_fits() {
        // 回 9 が直前。古い順に、上限に収まる所まで
        assert_eq!(victims(&[(5, 40), (9, 40), (2, 40), (7, 40)], 9, 100), vec![2, 0]);
        assert!(victims(&[(5, 40), (9, 40)], 9, 100).is_empty());
    }

    #[test]
    fn shelves_below_the_window_are_not_near() {
        let r = |x: f32, y: f32, w: f32, h: f32| Bounds { origin: gpui::point(px(x), px(y)), size: gpui::size(px(w), px(h)) };
        let (view, shelf) = (r(0., 0., 1100., 720.), |y: f32| r(240., y, 860., 200.));
        // 窓の下の棚は、枠どうしの重なりが無く、つぶれた枠になる
        assert!(!near(shelf(1500.).intersect(&view), view, r(240., 1500., 165., 165.)));
        assert!(near(shelf(500.).intersect(&view), view, r(240., 500., 165., 165.)));
        assert!(near(shelf(800.).intersect(&view), view, r(240., 800., 165., 165.)));
        assert!(!near(shelf(500.).intersect(&view), view, r(1300., 500., 165., 165.)));
    }

    #[test]
    fn another_size_stands_in_while_loading() {
        let image = |n: u32| Arc::new(RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(n, n))]));
        let (small, big, other) = (image(102), image(341), image(512));
        let mut items = HashMap::from([
            (("a".into(), Some(102)), (Pic::Ready(small), 1)),
            (("a".into(), Some(341)), (Pic::Ready(big.clone()), 1)),
            (("a".into(), Some(512)), (Pic::Failed, 1)),
            (("b".into(), Some(512)), (Pic::Ready(other), 1)),
        ]);
        // 同じ画像の、いちばん大きいもの。使ったので、捨てられないよう回を覚える
        assert_eq!(stand_in(&mut items, "a", 7).unwrap().id, big.id);
        assert_eq!(items[&("a".into(), Some(341))].1, 7);
        assert!(stand_in(&mut items, "c", 7).is_none());
    }

    #[test]
    fn keeps_what_is_on_screen() {
        assert!(victims(&[(9, 80), (9, 80), (10, 80)], 9, 100).is_empty());
    }

    #[test]
    fn step_covers_what_is_shown() {
        assert_eq!([40., 102., 103., 512., 513.].map(step), [Some(102), Some(102), Some(204), Some(512), None]);
    }

    #[test]
    fn shrinks_the_short_side_and_never_enlarges() {
        let of = |w, h, side| { let i = shrink(image::DynamicImage::new_rgb8(w, h), side); (i.width(), i.height()) };
        assert_eq!(of(640, 640, Some(102)), (102, 102));
        assert_eq!(of(1280, 640, Some(320)), (640, 320), "横長でも、枠を埋める短い辺を合わせる");
        assert_eq!(of(300, 300, Some(640)), (300, 300));
        assert_eq!(of(1280, 640, None), (1280, 640));
    }
}
