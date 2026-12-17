
use crate::json::parse;
use crate::nucleo::{build, DEMO_JSON};
pub fn grafico_svg() -> String {
    let g = build(&parse(DEMO_JSON).expect("demo")).expect("demo graph");
    let mut ranked: Vec<_> = g.nodes.iter().collect();
    ranked.sort_by(|x, y| g.degree(&y.id).cmp(&g.degree(&x.id)).then(x.id.cmp(&y.id)));
    let top: Vec<_> = ranked.into_iter().take(7).collect();
    let max = top.iter().map(|nd| g.degree(&nd.id)).max().unwrap_or(1).max(1);
    let mut bars = String::new();
    for (i, nd) in top.iter().enumerate() {
        let h = 180 * g.degree(&nd.id) / max; let x = 70 + i * 92; let y = 250 - h;
        bars.push_str(&format!("<rect x=\"{x}\" y=\"{y}\" width=\"56\" height=\"{h}\" rx=\"8\" fill=\"#a78bfa\"/><text x=\"{}\" y=\"{}\" text-anchor=\"middle\" fill=\"#f7f2e9\" font-size=\"15\">{}</text><text x=\"{}\" y=\"278\" text-anchor=\"middle\" fill=\"#d8cfc0\" font-size=\"11\">{}</text>",
            x + 28, y - 8, g.degree(&nd.id), x + 28, nd.id));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 720 310\" font-family=\"sans-serif\"><rect width=\"720\" height=\"310\" fill=\"#120a24\"/><text x=\"36\" y=\"42\" fill=\"#f7f2e9\" font-size=\"24\" font-weight=\"bold\">ARA 1303 · connections per entity (top 7)</text><line x1=\"50\" y1=\"250\" x2=\"690\" y2=\"250\" stroke=\"#a78bfa\"/>{bars}</svg>\n")
}
