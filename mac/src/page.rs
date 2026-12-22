// ページに入れるもの（open.spotify.com のメインフレームにだけ）。polyfill.js・bridge.js は Android と同じファイル
const SHIM: &str = include_str!("shim.js");
const POLYFILL: &str = include_str!("../../app/src/main/assets/polyfill.js");
const BRIDGE: &str = include_str!("../../app/src/main/assets/bridge.js");

/// settings_json は Store::settings_json() の JSON
pub fn init_script(settings_json: &str, device_name: &str) -> String {
    let name = serde_json::Value::from(device_name).to_string();
    format!(
        "if (location.host === 'open.spotify.com' && window.top === window) {{\n\
         window.__macSettings = {settings_json};\nwindow.__macDeviceName = {name};\n{SHIM}\n{POLYFILL}\n{BRIDGE}\n}}\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_script_is_valid_js() {
        let s = init_script(r#"{"adblock":"false"}"#, "Mac \"x\" </script>");
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("init.js");
        std::fs::write(&f, &s).unwrap();
        let out = std::process::Command::new("node").arg("--check").arg(&f).output().expect("node が要る");
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let shim = s.find("window.__native) return").unwrap();
        let poly = s.find("Media Session API を補う").unwrap();
        let bridge = s.find("Web Player とアプリ").unwrap();
        assert!(shim < poly && poly < bridge);
        assert!(s.starts_with("if (location.host === 'open.spotify.com' && window.top === window) {"));
    }
}
