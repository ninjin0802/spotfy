// 裏で Spotify Web Player を動かす WKWebView。gpui の窓に NativeView として置く
use block2::{Block, RcBlock};
use futures::channel::{mpsc, oneshot};
use gpui::{App, NativeView, Window};
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject, ClassBuilder, Sel};
use objc2::{class, msg_send, sel};
use objc2_foundation::{NSArray, NSRect, NSString, NSURL, NSURLRequest};
use std::ffi::{CStr, c_void};
use std::ptr::NonNull;
use std::sync::OnceLock;

#[link(name = "WebKit", kind = "framework")]
unsafe extern "C" {}

/// 裏で開いておくページ。画面は自前で描くので、いちばん軽い設定のページにする
/// （ホームを開くと、見えないカードのために WebContent が 250 MB ほど増える）
pub const HOME_URL: &str = "https://open.spotify.com/preferences";
pub const LOGIN_URL: &str = "https://accounts.spotify.com/login?continue=https%3A%2F%2Fopen.spotify.com%2F";
const UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";
/// ページからの知らせの名前（shim.js の window.webkit.messageHandlers.spotfy）
const HANDLER: &str = "spotfy";
/// ページのプロセス（WebContent）が落ちたときに、ページからの知らせと同じ口へ流す合図
pub const CRASHED: &str = r#"{"type":"webcontent-crashed"}"#;

/// 窓が隠れてもタイマーを遅らせない・ページを止めないための、非公開の設定（WKPreferences）
const PRIVATE_PREFS: [(&str, fn(&AnyObject) -> bool); 3] = [
    ("_setHiddenPageDOMTimerThrottlingEnabled:", |p| unsafe { set_off(p, sel!(_setHiddenPageDOMTimerThrottlingEnabled:)) }),
    ("_setHiddenPageDOMTimerThrottlingAutoIncreases:", |p| unsafe { set_off(p, sel!(_setHiddenPageDOMTimerThrottlingAutoIncreases:)) }),
    ("_setPageVisibilityBasedProcessSuppressionEnabled:", |p| unsafe { set_off(p, sel!(_setPageVisibilityBasedProcessSuppressionEnabled:)) }),
];

/// あれば false にして true を返す。無ければ何もしない（macOS の更新で消えることがある）
unsafe fn set_off(obj: &AnyObject, s: Sel) -> bool {
    let ok: bool = unsafe { msg_send![obj, respondsToSelector: s] };
    if ok {
        let f: unsafe extern "C" fn(&AnyObject, Sel, bool) = unsafe { std::mem::transmute(objc2::ffi::objc_msgSend as *const c_void) };
        unsafe { f(obj, s, false) };
    }
    ok
}

pub struct Web {
    pub view: NativeView,
    obj: Retained<AnyObject>,
    store: Retained<AnyObject>,
}

impl Web {
    /// scripts はページを読むたびに、始まりで入れる（メインフレームだけ）。
    /// 戻り値の 2 つ目は、無かった非公開の設定の名前（ログに残す）
    pub fn new(scripts: &[String], ipc: mpsc::UnboundedSender<String>, url: &str, window: &mut Window, cx: &mut App) -> anyhow::Result<(Web, Vec<&'static str>)> {
        let mut missing = Vec::new();
        // SAFETY: WebKit のクラスとメソッドを、型どおりにメインスレッドで呼ぶ
        let (obj, store) = unsafe {
            let config: Allocated<AnyObject> = msg_send![class!(WKWebViewConfiguration), alloc];
            let config: Retained<AnyObject> = msg_send![config, init];
            // 操作なしで鳴らしてよい（Android の mediaPlaybackRequiresUserGesture = false）
            let _: () = msg_send![&*config, setMediaTypesRequiringUserActionForPlayback: 0usize];
            let prefs: Retained<AnyObject> = msg_send![&*config, preferences];
            for (name, f) in PRIVATE_PREFS {
                if !f(&prefs) { missing.push(name); }
            }
            let ucc: Retained<AnyObject> = msg_send![&*config, userContentController];
            for src in scripts {
                let script: Allocated<AnyObject> = msg_send![class!(WKUserScript), alloc];
                let script: Retained<AnyObject> = msg_send![script, initWithSource: &*NSString::from_str(src), injectionTime: 0isize, forMainFrameOnly: true];
                let _: () = msg_send![&*ucc, addUserScript: &*script];
            }
            // 受け取り口は userContentController が持ち続ける。navigationDelegate は弱い参照なので、同じものを渡す
            let recv = receiver(ipc);
            let _: () = msg_send![&*ucc, addScriptMessageHandler: &*recv, name: &*NSString::from_str(HANDLER)];
            let store: Retained<AnyObject> = msg_send![&*config, websiteDataStore];

            let web: Allocated<AnyObject> = msg_send![class!(WKWebView), alloc];
            let web: Retained<AnyObject> = msg_send![web, initWithFrame: NSRect::ZERO, configuration: &*config];
            let _: () = msg_send![&*web, setCustomUserAgent: &*NSString::from_str(UA)];
            let _: () = msg_send![&*web, setNavigationDelegate: &*recv];
            if !set_off(&web, sel!(_setWindowOcclusionDetectionEnabled:)) { missing.push("_setWindowOcclusionDetectionEnabled:"); }
            (web, store)
        };
        // SAFETY: obj は WKWebView
        let view = unsafe { NativeView::new(NonNull::from(&*obj).cast(), window, cx) }.map_err(|e| anyhow::anyhow!("NativeView を作れない: {e:?}"))?;
        let web = Web { view, obj, store };
        web.load(url);
        Ok((web, missing))
    }

    pub fn load(&self, url: &str) {
        let Some(u) = NSURL::URLWithString(&NSString::from_str(url)) else { return };
        let req = NSURLRequest::requestWithURL(&u);
        // SAFETY: WKWebView の loadRequest:
        let _: *mut AnyObject = unsafe { msg_send![&*self.obj, loadRequest: &*req] };
    }

    pub fn eval(&self, js: &str) {
        // SAFETY: completionHandler は無し（nil）でよい
        let _: () = unsafe { msg_send![&*self.obj, evaluateJavaScript: &*NSString::from_str(js), completionHandler: std::ptr::null::<AnyObject>()] };
    }

    /// いま開いているページの URL
    pub fn url(&self) -> Option<String> {
        // SAFETY: WKWebView の URL は NSURL か nil
        let u: Option<Retained<NSURL>> = unsafe { msg_send![&*self.obj, URL] };
        u.and_then(|u| u.absoluteString()).map(|s| s.to_string())
    }

    /// サイトのデータを全部消してから、ログインのページを開く
    pub fn logout(&self) {
        let web = self.obj.clone();
        let done = RcBlock::new(move || {
            if let Some(u) = NSURL::URLWithString(&NSString::from_str(LOGIN_URL)) {
                // SAFETY: WKWebView の loadRequest:（completionHandler はメインスレッドで呼ばれる）
                let _: *mut AnyObject = unsafe { msg_send![&*web, loadRequest: &*NSURLRequest::requestWithURL(&u)] };
            }
        });
        // SAFETY: WKWebsiteDataStore の removeDataOfTypes:modifiedSince:completionHandler:
        unsafe {
            let types: Retained<AnyObject> = msg_send![class!(WKWebsiteDataStore), allWebsiteDataTypes];
            let since: Retained<AnyObject> = msg_send![class!(NSDate), distantPast];
            let _: () = msg_send![&*self.store, removeDataOfTypes: &*types, modifiedSince: &*since, completionHandler: &*done];
        }
    }

    /// Spotify のログインの Cookie（sp_dc）があるか。値は読まない
    pub fn is_logged_in(&self) -> oneshot::Receiver<bool> {
        let (tx, rx) = oneshot::channel();
        let tx = std::cell::Cell::new(Some(tx));
        let block = RcBlock::new(move |cookies: NonNull<NSArray<AnyObject>>| {
            // SAFETY: WebKit は NSHTTPCookie の配列を渡す
            let cookies = unsafe { cookies.as_ref() };
            let found = cookies.iter().any(|c| unsafe {
                let name: Retained<NSString> = msg_send![&*c, name];
                let domain: Retained<NSString> = msg_send![&*c, domain];
                name.to_string() == "sp_dc" && domain.to_string().ends_with("spotify.com")
            });
            if let Some(tx) = tx.take() { let _ = tx.send(found); }
        });
        // SAFETY: httpCookieStore の getAllCookies: は、メインスレッドで block を呼ぶ
        unsafe {
            let cs: Retained<AnyObject> = msg_send![&*self.store, httpCookieStore];
            let _: () = msg_send![&*cs, getAllCookies: &*block];
        }
        rx
    }
}

/// WebView の中で開いてよい行き先か。ほかのスキームを通すと、WebKit が確かめずにほかのアプリを開く
fn opens_inside(scheme: &str) -> bool { ["https", "http", "about", "blob", "data"].iter().any(|s| scheme.eq_ignore_ascii_case(s)) }

/// ページからの知らせを受け取るオブジェクト。open.spotify.com のメインフレームから来た文字列だけを通す。
/// ページのプロセスが落ちたときも、ここから CRASHED を流す（navigationDelegate を兼ねる）
fn receiver(sender: mpsc::UnboundedSender<String>) -> Retained<AnyObject> {
    const SENDER: &CStr = c"sender";
    fn sender_of(this: &AnyObject) -> Option<&mpsc::UnboundedSender<String>> {
        let ivar = this.class().instance_variable(SENDER)?;
        // SAFETY: ivar には下で置いた送り口があり、解放しない
        Some(unsafe { &*(*ivar.load::<*mut c_void>(this)).cast::<mpsc::UnboundedSender<String>>() })
    }
    extern "C" fn crashed(this: &AnyObject, _: Sel, _: *mut AnyObject) {
        if let Some(sender) = sender_of(this) { sender.unbounded_send(CRASHED.into()).ok(); }
    }
    extern "C" fn decide(_: &AnyObject, _: Sel, _: *mut AnyObject, action: *mut AnyObject, prefs: *mut AnyObject, answer: &Block<dyn Fn(isize, *mut AnyObject)>) {
        // SAFETY: WebKit は生きている WKNavigationAction と WKWebpagePreferences を渡す
        let policy = unsafe {
            let request: Retained<AnyObject> = msg_send![action, request];
            let url: Option<Retained<NSURL>> = msg_send![&*request, URL];
            let text = |s: Option<Retained<NSString>>| s.map(|s| s.to_string()).unwrap_or_default();
            let scheme = text(url.as_ref().and_then(|u| u.scheme()));
            // Web Player は JIT 無しで動かす（ロックダウンモード。WebContent が 300 MB から 150 MB に減る）。ログインのページはふつうに動かす
            if text(url.as_ref().and_then(|u| u.host())) == "open.spotify.com" && msg_send![prefs, respondsToSelector: sel!(setLockdownModeEnabled:)] {
                let _: () = msg_send![prefs, setLockdownModeEnabled: true];
            }
            opens_inside(&scheme) as isize
        };
        // WKNavigationActionPolicy：1 が開く、0 がやめる
        answer.call((policy, prefs));
    }
    extern "C" fn received(this: &AnyObject, _: Sel, _: *mut AnyObject, message: *mut AnyObject) {
        let Some(sender) = sender_of(this) else { return };
        // SAFETY: WebKit は生きている WKScriptMessage を渡す
        unsafe {
            let frame: Retained<AnyObject> = msg_send![message, frameInfo];
            let main: bool = msg_send![&*frame, isMainFrame];
            let origin: Retained<AnyObject> = msg_send![&*frame, securityOrigin];
            let protocol: Retained<NSString> = msg_send![&*origin, protocol];
            let host: Retained<NSString> = msg_send![&*origin, host];
            if !main || protocol.to_string() != "https" || host.to_string() != "open.spotify.com" { return; }
            // postMessage(undefined) などで nil が来ても落ちない
            let body: Option<Retained<AnyObject>> = msg_send![message, body];
            let Some(body) = body else { return };
            let is_text: bool = msg_send![&*body, isKindOfClass: class!(NSString)];
            if !is_text { return; }
            let text: &NSString = &*(Retained::as_ptr(&body) as *const NSString);
            sender.unbounded_send(text.to_string()).ok();
        }
    }
    static CLASS: OnceLock<&'static AnyClass> = OnceLock::new();
    let class = CLASS.get_or_init(|| {
        let mut b = ClassBuilder::new(c"SpotfyScriptReceiver", class!(NSObject)).expect("ここでだけ登録する");
        b.add_ivar::<*mut c_void>(SENDER);
        // SAFETY: -userContentController:didReceiveScriptMessage: と同じ形
        unsafe { b.add_method(sel!(userContentController:didReceiveScriptMessage:), received as extern "C" fn(_, _, _, _)) };
        // SAFETY: WKNavigationDelegate の -webViewWebContentProcessDidTerminate: と同じ形
        unsafe { b.add_method(sel!(webViewWebContentProcessDidTerminate:), crashed as extern "C" fn(_, _, _)) };
        // SAFETY: WKNavigationDelegate の -webView:decidePolicyForNavigationAction:preferences:decisionHandler: と同じ形
        unsafe { b.add_method(sel!(webView:decidePolicyForNavigationAction:preferences:decisionHandler:), decide as extern "C" fn(_, _, _, _, _, _)) };
        b.register()
    });
    // SAFETY: NSObject から作ったクラス。WebView がアプリの間ずっと持つので、送り口は解放しない
    unsafe {
        let r: Allocated<AnyObject> = msg_send![*class, alloc];
        let r: Retained<AnyObject> = msg_send![r, init];
        if let Some(ivar) = class.instance_variable(SENDER) {
            ivar.load_ptr::<*mut c_void>(&r).write(Box::into_raw(Box::new(sender)).cast());
        }
        r
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn other_apps_are_not_opened() {
        for ok in ["https", "HTTP", "about", "blob", "data"] { assert!(super::opens_inside(ok), "{ok}"); }
        for ng in ["spotify", "intent", "file", "mailto", "x-apple.systempreferences", ""] { assert!(!super::opens_inside(ng), "{ng}"); }
    }
}
