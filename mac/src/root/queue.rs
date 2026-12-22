// キュー
use crate::*;

impl Root {
    pub(crate) fn load_queue(&mut self, cx: &mut Context<Self>) {
        self.queue_for = self.state.as_ref().map(|s| s.uri.clone()).unwrap_or_default();
        self.run(api::queue_list(&self.bridge), "queueList", cx, |this, q, _| this.queue = Some(q));
    }

    /// 操作の 300 ms 後に読み直す（Web Player に反映されるのを待つ）
    pub(crate) fn reload_queue_soon(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            cx.background_executor().timer(Duration::from_millis(300)).await;
            let _ = this.update(cx, |this, cx| this.load_queue(cx));
        }).detach();
    }

    pub(crate) fn queue_skip(&mut self, i: &queue::QItem, cx: &mut Context<Self>) {
        self.run(api::skip_to(&self.bridge, i), "skipTo", cx, |_, _, _| {});
        self.reload_queue_soon(cx);
    }

    pub(crate) fn queue_remove(&mut self, i: &queue::QItem, cx: &mut Context<Self>) {
        if let Some(q) = self.queue.as_mut() { q.queued.retain(|x| x != i); q.next.retain(|x| x != i); }
        self.run(api::unqueue(&self.bridge, i), "unqueue", cx, |_, _, _| {});
        self.reload_queue_soon(cx);
        cx.notify();
    }

    /// つかんだ行を放す。動いていれば並びを先に替え、橋に送る
    pub(crate) fn queue_drop(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.qdrag.take() else { return };
        cx.notify();
        let Some(q) = self.queue.as_mut() else { return };
        let list = if d.section == 0 { &mut q.queued } else { &mut q.next };
        if d.from >= list.len() { return; }
        let to = queue::drop_index(d.from, d.dy, ui::queue::ROW_H, list.len());
        let x = list.remove(d.from);
        list.insert(to, x);
        if let Some((item, target, after)) = queue::reorder_args(list, to, d.from) {
            self.run(api::reorder(&self.bridge, &item, &target, after), "reorder", cx, |_, _, _| {});
            self.reload_queue_soon(cx);
        }
    }
}
