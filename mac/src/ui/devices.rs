// デバイスのシート（Android の Sheets.kt の DevicesSheet）
use crate::Root;
use crate::i18n::tr;
use crate::icons::icon;
use crate::model::device_icon;
use crate::theme::Colors;
use gpui::{AnyElement, Context, SharedString, div, prelude::*, px, rgb};

fn row(id: String, name: &'static str, title: String, sub: String, on: bool, c: Colors) -> gpui::Stateful<gpui::Div> {
    let color = rgb(if on { c.accent } else { c.fg });
    div().id(SharedString::from(id)).w_full().px_4().py(px(10.)).flex().items_center().gap_4().cursor_pointer().hover(|s| s.bg(rgb(c.surface2)))
        .child(icon(name).size(px(32.)).text_color(color))
        .child(div().flex_1().min_w_0().flex().flex_col()
            .child(div().text_size(px(16.)).truncate().text_color(color).child(title))
            .child(div().text_size(px(13.)).truncate().text_color(rgb(if on { c.accent } else { c.sub })).child(sub)))
}

pub fn devices_sheet(root: &Root, cx: &mut Context<Root>) -> AnyElement {
    let c = root.colors;
    let body = match &root.devices {
        None => div().p_4().text_size(px(14.)).text_color(rgb(c.sub)).child(tr("デバイスを探しています…", "Looking for devices…")).into_any_element(),
        Some(d) => {
            let busy = root.dev_busy.as_deref();
            let me = d.self_id.clone();
            let here = d.active == d.self_id;
            let status = if busy == Some(me.as_str()) { tr("接続中…", "Connecting…") } else if here { tr("再生中", "Now playing") } else { tr("この Mac で再生", "Play on this Mac") };
            let mut rows = vec![row("dev-self".into(), "dev/computer", tr("この Mac", "This Mac").into(), status.into(), here, c)
                .on_click(cx.listener(move |this, _, _, cx| this.transfer_to(&me, cx))).into_any_element()];
            rows.push(div().my_2().w_full().h(px(1.)).bg(rgb(c.surface2)).into_any_element());
            let others: Vec<_> = d.list.iter().filter(|x| x.id != d.self_id).collect();
            if others.is_empty() {
                rows.push(div().px_4().py_2().text_size(px(14.)).text_color(rgb(c.sub)).child(tr("ほかのデバイスは見つかりませんでした", "No other devices found")).into_any_element());
            }
            for dev in others {
                let on = dev.id == d.active;
                let sub = if busy == Some(dev.id.as_str()) { tr("接続中…", "Connecting…") }
                    else if root.dev_failed.as_deref() == Some(dev.id.as_str()) { tr("接続できませんでした", "Couldn't connect") }
                    else if on { tr("再生中", "Now playing") } else { "Spotify Connect" };
                let id = dev.id.clone();
                rows.push(row(format!("dev-{}", dev.id), device_icon(&dev.kind), dev.name.clone(), sub.into(), on, c)
                    .on_click(cx.listener(move |this, _, _, cx| this.transfer_to(&id, cx))).into_any_element());
            }
            rows.push(div().px_4().py_3().text_size(px(13.)).text_color(rgb(c.sub))
                .child(tr("同じ Spotify アカウントでログインしているスピーカー・テレビ・PC・ゲーム機などが表示されます。", "Speakers, TVs, computers and game consoles signed in to the same Spotify account appear here.")).into_any_element());
            div().pb_2().children(rows).into_any_element()
        }
    };
    crate::ui::sheet::sheet(Some(tr("デバイスに接続", "Connect to a device")), body, c, cx)
}
