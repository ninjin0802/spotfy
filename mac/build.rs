// Android の Theme.kt にあるアイコンのパスを読み、SVG にして OUT_DIR/icons.rs に書く（写しを持たない）
use std::fmt::Write as _;

const THEME: &str = "../app/src/main/java/com/ninjin/spotifyweb/Theme.kt";

fn main() {
    println!("cargo:rerun-if-changed={THEME}");
    let src = std::fs::read_to_string(THEME).expect("Theme.kt を読めない");
    let mut out = String::from("pub static ICONS: &[(&str, &str)] = &[\n");
    let mut count = 0;
    for (object, prefix) in [("ClassicIcons", ""), ("GlassIcons", "glass/")] {
        let start = src.find(&format!("object {object} {{")).unwrap_or_else(|| panic!("Theme.kt に {object} が無い"));
        let body = &src[start..];
        let body = &body[..body.find("\n}").expect("object の終わりが無い")];
        for line in body.lines() {
            // val name = icon("…") / line("…", 2f)
            let Some(rest) = line.trim().strip_prefix("val ") else { continue };
            let Some((name, call)) = rest.split_once(" = ") else { continue };
            let (fill, call) = if let Some(c) = call.strip_prefix("icon(\"") { (true, c) } else if let Some(c) = call.strip_prefix("line(\"") { (false, c) } else { continue };
            let Some((d, tail)) = call.split_once('"') else { continue };
            let width = tail.trim_start_matches(", ").split('f').next().filter(|w| !w.is_empty() && !w.starts_with(')')).unwrap_or("1.8");
            let path = if fill {
                format!(r#"<path fill="white" d="{d}"/>"#)
            } else {
                format!(r#"<path fill="none" stroke="white" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round" d="{d}"/>"#)
            };
            let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">{path}</svg>"#);
            writeln!(out, "    ({:?}, {:?}),", format!("{prefix}{name}"), svg).unwrap();
            count += 1;
        }
    }
    // Theme.kt の書き方が変わって 1 つも拾えないときは、気づけるように止める
    assert!(count >= 20, "Theme.kt からアイコンを読めない（{count} 個）");
    out.push_str("];\n");
    std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("icons.rs"), out).unwrap();
}
