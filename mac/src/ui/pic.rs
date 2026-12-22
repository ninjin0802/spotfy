// 画像。gpui の img() は画面の外の分まで読み、読んだものを終わるまで持ち続ける。
// ここでは見えそうな所だけ読み、持つ量に上限を付けて、しばらく出していないものから捨てる
use gpui::{App, Bounds, Canvas, Corners, Global, ImageCacheItem, ObjectFit, Pixels, RenderImage, Resource, SharedString, Window, canvas, px};
use std::collections::HashMap;
use std::sync::Arc;

/// 広げた画像を持つ量の上限（300×300 で約 65 枚）
const CAP: usize = 24 * 1024 * 1024;
/// 見える所からこれだけ外側まで、先に読んでおく
const AHEAD: f32 = 150.;

#[derive(Default)]
struct Pics { frame: u64, items: HashMap<SharedString, (ImageCacheItem, u64)> }
impl Global for Pics {}

fn bytes(i: &RenderImage) -> usize { (0..i.frame_count()).filter_map(|n| i.as_bytes(n)).map(<[u8]>::len).sum() }

/// 上限に収まるまで捨てるものの番号。items は（最後に出した回, 大きさ）。直前の回に出したものは、上限を超えていても残す
fn victims(items: &[(u64, usize)], last: u64, cap: usize) -> Vec<usize> {
    let mut total: usize = items.iter().map(|i| i.1).sum();
    let mut old: Vec<usize> = (0..items.len()).filter(|&i| items[i].0 < last && items[i].1 > 0).collect();
    old.sort_by_key(|&i| items[i].0);
    old.into_iter().take_while(|&i| { let over = total > cap; if over { total -= items[i].1; } over }).collect()
}

/// 画面を描き直すたびに呼ぶ
pub fn next_frame(window: &mut Window, cx: &mut App) {
    let pics = cx.default_global::<Pics>();
    let last = pics.frame;
    pics.frame += 1;
    // 読めなかったものは、画面から外れたら忘れて、次に出すときに読み直す
    pics.items.retain(|_, (i, used)| *used >= last || !matches!(i.get(), Some(Err(_))));
    let loaded: Vec<(SharedString, u64, Arc<RenderImage>)> = pics.items.iter().filter_map(|(k, (i, used))| Some((k.clone(), *used, i.get()?.ok()?))).collect();
    let sizes: Vec<(u64, usize)> = loaded.iter().map(|(_, used, i)| (*used, bytes(i))).collect();
    for n in victims(&sizes, last, CAP) {
        cx.default_global::<Pics>().items.remove(&loaded[n].0);
        cx.drop_image(loaded[n].2.clone(), Some(window));
    }
}

/// 読めなかったものを忘れて、次に描くときに読み直す（橋の準備ができた＝つながったとき）
pub fn forget_failed(cx: &mut App) { cx.default_global::<Pics>().items.retain(|_, (i, _)| !matches!(i.get(), Some(Err(_)))); }

fn load(url: &SharedString, window: &mut Window, cx: &mut App) -> Option<Arc<RenderImage>> {
    let frame = cx.default_global::<Pics>().frame;
    if !cx.global::<Pics>().items.contains_key(url) {
        let item = ImageCacheItem::new(&Resource::Uri(url.clone().into()), cx);
        cx.default_global::<Pics>().items.insert(url.clone(), (item, frame));
    }
    let (item, used) = cx.default_global::<Pics>().items.get_mut(url)?;
    *used = frame;
    item.use_image(window)?.ok()
}

/// 枠いっぱいに切り抜いて出す画像。大きさは呼ぶ側が付ける。読めるまで・読めないときは何も描かない
pub fn pic(url: &str, corners: impl Into<Corners<Pixels>>) -> Canvas<Option<Arc<RenderImage>>> {
    let (url, corners) = (SharedString::from(url.to_string()), corners.into());
    canvas(
        move |b, window, cx| {
            let near: Bounds<Pixels> = window.content_mask().bounds.dilate(px(AHEAD));
            if url.is_empty() || !near.intersects(&b) { return None; }
            load(&url, window, cx)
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
    fn keeps_what_is_on_screen() {
        assert!(victims(&[(9, 80), (9, 80), (10, 80)], 9, 100).is_empty());
        // まだ読めていない・大きさの無いものは数に入れない
        assert_eq!(victims(&[(1, 0), (2, 80), (9, 80)], 9, 100), vec![1]);
    }
}
