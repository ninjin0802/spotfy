// 画像を読む口。gpui の img(url) がここを通る。Spotify の画像の置き場だけを https で読み、Cookie・認証は送らない
use gpui::http_client::{AsyncBody, HttpClient, Request, Response, Url, http::HeaderValue};
use futures::future::BoxFuture;
use std::io::Read;

/// 1 枚の上限
pub const MAX_BYTES: usize = 8 * 1024 * 1024;

/// 読んでよい URL か。https で、ホストが *.scdn.co か *.spotifycdn.com（ユーザー名・ポートの付いたものは断る）
pub fn allowed(url: &str) -> bool {
    let Ok(u) = Url::parse(url) else { return false };
    let host = u.host_str().unwrap_or_default();
    u.scheme() == "https" && u.username().is_empty() && u.password().is_none() && u.port().is_none()
        && [".scdn.co", ".spotifycdn.com"].iter().any(|d| host.ends_with(d))
}

/// max を超えたら Err
pub fn read_limited(r: impl Read, max: usize) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    r.take(max as u64 + 1).read_to_end(&mut buf)?;
    if buf.len() > max { return Err(std::io::Error::other("画像が大きすぎる")); }
    Ok(buf)
}

fn fetch(url: &str) -> anyhow::Result<Vec<u8>> {
    // 証明書と接続を使い回す（1 枚ごとに作ると、そのたびに証明書を全部読む）
    static AGENT: std::sync::LazyLock<ureq::Agent> = std::sync::LazyLock::new(|| {
        // リダイレクトは追わない（追った先が置き場の外になりうる）
        ureq::Agent::config_builder().max_redirects(0).timeout_global(Some(std::time::Duration::from_secs(20))).build().into()
    });
    let resp = AGENT.get(url).call()?;
    Ok(read_limited(resp.into_body().into_reader(), MAX_BYTES)?)
}

/// 置き場の中の画像だけ読む（ジャケットの色を出すため）
pub fn fetch_image(url: &str) -> anyhow::Result<Vec<u8>> {
    if !allowed(url) { anyhow::bail!("読まない URL"); }
    fetch(url)
}

pub struct ImageClient;

impl HttpClient for ImageClient {
    fn user_agent(&self) -> Option<&HeaderValue> { None }
    fn proxy(&self) -> Option<&Url> { None }
    fn send(&self, req: Request<AsyncBody>) -> BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
        let url = req.uri().to_string();
        let (tx, rx) = futures::channel::oneshot::channel();
        if allowed(&url) {
            // shortcut: 1 枚ごとにスレッドを立てる。画面に何百枚も出して重くなったら、決まった数のスレッドで回す
            std::thread::spawn(move || { let _ = tx.send(fetch(&url)); });
        } else {
            let _ = tx.send(Err(anyhow::anyhow!("読まない URL")));
        }
        Box::pin(async move {
            let bytes = rx.await??;
            Ok(Response::builder().status(200).body(AsyncBody::from(bytes))?)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_host_allowlist() {
        for ok in ["https://i.scdn.co/image/ab67616d0000b273", "https://mosaic.scdn.co/640/ab67", "https://image-cdn-ak.spotifycdn.com/image/ab67"] {
            assert!(allowed(ok), "{ok}");
        }
        for ng in ["http://i.scdn.co/image/x", "https://evil.com/i.scdn.co", "https://i.scdn.co.evil.com/", "https://user:pw@i.scdn.co/", "https://i.scdn.co:8443/x", "file:///etc/passwd", "", "https://scdn.co.evil/x", "https://xscdn.co/x"] {
            assert!(!allowed(ng), "{ng}");
        }
    }

    #[test]
    fn image_too_large() {
        assert_eq!(read_limited(&[1u8; 10][..], 10).unwrap().len(), 10);
        assert!(read_limited(&[1u8; 11][..], 10).is_err());
    }
}
