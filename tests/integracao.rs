
use ara1303::grafico::grafico_svg;
use ara1303::json::parse;
use ara1303::nucleo::{build, explore, explore_json, DEMO_JSON};
use ara1303::web::PAGINA;
fn demo_result() -> ara1303::json::Value { parse(&explore_json(DEMO_JSON).unwrap()).unwrap() }
#[test]
fn demo_counts() {
    let r = demo_result();
    assert_eq!(r.get("entities").unwrap().as_num(), Some(11.0));
    assert_eq!(r.get("connections").unwrap().as_num(), Some(12.0));
    assert_eq!(r.get("componentCount").unwrap().as_num(), Some(2.0));
}
#[test]
fn hubs_and_isolated() {
    let g = build(&parse(DEMO_JSON).unwrap()).unwrap();
    assert_eq!(g.degree("market"), 5);
    assert!(g.hubs().iter().any(|n| n.id == "market"));
    assert_eq!(g.isolated().len(), 1);
    assert_eq!(g.isolated()[0].id, "lighthouse");
}
#[test]
fn shortest_path_and_unreachable() {
    let g = build(&parse(DEMO_JSON).unwrap()).unwrap();
    let p = g.shortest_path("ana", "railway").unwrap();
    assert_eq!(p.first().unwrap(), "ana"); assert_eq!(p.last().unwrap(), "railway");
    assert!(p.len() <= 4);
    assert!(g.shortest_path("ana", "lighthouse").is_none());
    assert!(g.shortest_path("ana", "nope").is_none());
}
#[test]
fn triangles_and_cross_kind() {
    let g = build(&parse(DEMO_JSON).unwrap()).unwrap();
    assert!(g.triangles() >= 1); assert!(g.cross_kind_edges() >= 5);
}
#[test]
fn validation() {
    assert!(explore(&parse(r#"{"nodes":[]}"#).unwrap()).is_err());
    assert!(explore(&parse(r#"{"nodes":[{"id":"a"},{"id":"a"}]}"#).unwrap()).is_err());
    assert!(explore(&parse(r#"{"nodes":[{"id":"a"}],"edges":[{"a":"a","b":"b"}]}"#).unwrap()).is_err());
    assert!(explore(&parse(r#"{"nodes":[{"id":"a"}],"edges":[{"a":"a","b":"a"}]}"#).unwrap()).is_err());
    assert!(explore_json("{not json").is_err());
}
#[test]
fn duplicate_edges_counted_once() {
    let r = parse(&explore_json(r#"{"nodes":[{"id":"a"},{"id":"b"}],
        "edges":[{"a":"a","b":"b"},{"a":"b","b":"a"}]}"#).unwrap()).unwrap();
    assert_eq!(r.get("connections").unwrap().as_num(), Some(1.0));
}
#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg()); assert!(grafico_svg().contains("ARA 1303"));
}
#[test]
fn trilingual_same_keys() {
    let start = PAGINA.find("const I18N=").unwrap() + "const I18N=".len();
    let end = PAGINA[start..].find(";let lang").unwrap() + start;
    let d = parse(&PAGINA[start..end]).unwrap();
    let keys = |l: &str| { let mut k: Vec<String> = match d.get(l).unwrap() {
        ara1303::json::Value::Obj(m) => m.keys().cloned().collect(), _ => vec![] }; k.sort(); k };
    assert_eq!(keys("pt"), keys("en")); assert_eq!(keys("es"), keys("en"));
    for token in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
        "localStorage.getItem('ara1303-lang')||'en'", "localStorage.setItem('ara1303-lang'",
        "document.documentElement.lang"] { assert!(PAGINA.contains(token), "{token}"); }
}
#[test]
fn readmes_crosslink() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let s = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {f}"));
        assert!(s.contains("README.pt-BR.md") && s.contains("README.es.md") && s.contains("assets/demo.gif"));
    }
}
