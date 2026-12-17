// Compile the same closed set of rules into a browser module and a native script.
// No runtime filesystem, network, or dynamic code loading.
use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=rules");
    let mut games: Vec<_> = fs::read_dir("rules/games")
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|v| v == "js"))
        .collect();
    games.sort();
    let mut source = String::new();
    for file in ["lib", "words", "shell", "standard"]
        .map(|s| PathBuf::from(format!("rules/{s}.js")))
        .into_iter()
        .chain(games)
        .chain([PathBuf::from("rules/session.js")])
    {
        source.push_str(&fs::read_to_string(file).unwrap());
        source.push_str("\n;\n");
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("rules.js"), &source).unwrap();
    let module = format!("export function makeCollection() {{\n{source}\nreturn dispatch;\n}}");
    fs::write(
        out.join("bindings.rs"),
        format!(
            r#"
 #[wasm_bindgen::prelude::wasm_bindgen(inline_js={module:?})]
 extern "C" {{ fn makeCollection() -> js_sys::Function; }}
 "#
        ),
    )
    .unwrap();
}
