use ara1251::grafico::grafico_svg;
use ara1251::json;
use ara1251::nucleo::{demo_items, diagnose, items_from_json, Item};
use ara1251::web::{health_json, PAGE};

#[test]
fn demo_diagnosis() {
    let r = diagnose(&demo_items()).unwrap();
    assert_eq!(r.rows.len(), 4);
    assert_eq!(r.critical, 1);
    assert_eq!(r.rows[1].status, "critical");
    assert_eq!(r.rows[2].status, "premium-risk");
}
#[test]
fn margin_and_suggested_price() {
    let items = vec![Item { name: "X".into(), cost: 7.0, price: 10.0, units: 100.0, competitor: 0.0 }];
    let r = diagnose(&items).unwrap();
    assert_eq!(r.rows[0].margin_pct, 30.0);
    assert_eq!(r.rows[0].suggested_price, 10.0);
    assert_eq!(r.rows[0].contribution, 300.0);
}
#[test]
fn invalid_items_fail() {
    assert!(diagnose(&[]).is_err());
    let bad = vec![Item { name: "X".into(), cost: 1.0, price: 0.0, units: 1.0, competitor: 0.0 }];
    assert!(diagnose(&bad).is_err());
}
#[test]
fn json_input_roundtrip() {
    let v = json::parse(r#"{"items":[{"name":"Mug","cost":11,"price":12.9,"units":210,"competitor":12.5}]}"#).unwrap();
    let items = items_from_json(&v).unwrap();
    assert_eq!(diagnose(&items).unwrap().rows[0].status, "thin");
    assert!(json::parse("{oops").is_err());
}
#[test]
fn grafico_deterministic() { assert_eq!(grafico_svg(), grafico_svg()); assert!(grafico_svg().contains("<svg")); }
#[test]
fn health() { assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1251\",\"porta\":12510}"); }
#[test]
fn i18n_three_dictionaries_same_keys() {
    for lg in ["en:", "pt:", "es:"] { assert!(PAGE.contains(lg), "{lg}"); }
    for k in ["title","subtitle","hero1","hero2","hero3","run","demo","input","result","summary","items","ok","err","note","footer"] {
        assert!(PAGE.matches(&format!("\"{k}\"")).count() >= 3, "{k}");
    }
}
#[test]
fn i18n_selector_localstorage_en_default() {
    for lg in ["en", "pt", "es"] { assert!(PAGE.contains(&format!("data-lang=\"{lg}\""))); }
    assert!(PAGE.contains("localStorage.getItem(\"ara1251-lang\")||\"en\""));
    assert!(PAGE.contains("localStorage.setItem(\"ara1251-lang\",lang)"));
}
#[test]
fn readmes_exist_and_link() {
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(name).unwrap();
        assert!(txt.contains("README.pt-BR.md") && txt.contains("README.es.md") && txt.contains("assets/demo.gif"), "{name}");
    }
}
