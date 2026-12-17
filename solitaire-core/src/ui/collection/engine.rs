use serde::Deserialize;
#[derive(Deserialize, Default)]
pub(super) struct Board {
    pub title: String,
    pub rules: String,
    pub seed: String,
    pub options: Vec<String>,
    pub cards: Vec<(f64, f64, f64, i8, usize)>,
    pub rings: Vec<(f64, f64, f64, f64, f64, String)>,
    pub labels: Vec<(f64, f64, String, bool)>,
    pub size: [f64; 2],
    pub undo: usize,
    pub done: bool,
    pub message: String,
    pub counts: String,
    pub buttons: Vec<(String, bool)>,
}
#[cfg(target_arch = "wasm32")]
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
#[cfg(target_arch = "wasm32")]
pub(super) struct Engine(js_sys::Function);
#[cfg(target_arch = "wasm32")]
impl Engine {
    pub fn new() -> Result<Self, String> {
        Ok(Self(makeCollection()))
    }
    pub fn call(&self, msg: &str) -> Result<String, String> {
        self.0
            .call1(&wasm_bindgen::JsValue::NULL, &msg.into())
            .map_err(|e| format!("{e:?}"))?
            .as_string()
            .ok_or_else(|| "Missing table".into())
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub(super) struct Engine(rquickjs::Context);
#[cfg(not(target_arch = "wasm32"))]
impl Engine {
    pub fn new() -> Result<Self, String> {
        let rt = rquickjs::Runtime::new().map_err(|e| e.to_string())?;
        let engine = Self(rquickjs::Context::full(&rt).map_err(|e| e.to_string())?);
        engine.eval(include_str!(concat!(env!("OUT_DIR"), "/rules.js")))?;
        Ok(engine)
    }
    fn eval(&self, src: &str) -> Result<(), String> {
        use rquickjs::CatchResultExt;
        self.0.with(|ctx| {
            ctx.eval::<(), _>(src)
                .catch(&ctx)
                .map_err(|e| e.to_string())
        })
    }
    pub fn call(&self, msg: &str) -> Result<String, String> {
        use rquickjs::CatchResultExt;
        self.0.with(|ctx| {
            ctx.globals()
                .get::<_, rquickjs::Function>("dispatch")
                .and_then(|f| f.call((msg,)))
                .catch(&ctx)
                .map_err(|e| e.to_string())
        })
    }
}
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn play_collection() {
        let e = Engine::new().unwrap();
        e.eval(include_str!("../../../rules/checks.js")).unwrap();
        let games: Vec<(String, String)> =
            serde_json::from_str(&e.call(r#"["list"]"#).unwrap()).unwrap();
        assert_eq!(games.len(), 55);
        e.eval("if (Object.values(GAMES).reduce((n,d)=>n+variantsOf(d).length,0)!==67) throw Error('missing configuration')").unwrap();
        for (id, _) in games {
            let run = |msg: serde_json::Value| -> Board {
                let s = e
                    .call(&msg.to_string())
                    .unwrap_or_else(|err| panic!("{id}: {err}"));
                serde_json::from_str(&s).unwrap_or_else(|err| panic!("{id}: {err}: {s}"))
            };
            let b = run(json!(["open", id, 43120]));
            assert!(!b.cards.is_empty(), "{id}");
            assert_eq!(b.cards, run(json!(["code", b.seed])).cards, "{id}");
            for &(_, _, _, rank, suit) in &b.cards {
                assert!((-1..=13).contains(&rank) && suit < 4, "{id}");
            }
            for i in 0..b.options.len() {
                run(json!(["option", i]));
            }
            for (i, _) in b.buttons.iter().enumerate() {
                run(json!(["button", i]));
                run(json!(["undo"]));
            }
            for &(x, y, ..) in b.cards.iter().rev().take(3) {
                run(json!(["click", x, y]));
            }
            e.eval(&format!("{{const r=checkGame(GAMES['{id}'],{{deals:3,steps:60}}); if(!r.actions || Object.keys(r.fails).length) throw Error(JSON.stringify(r));}}")).unwrap();
        }
    }
}
