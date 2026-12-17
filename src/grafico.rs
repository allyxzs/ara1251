//! Deterministic SVG: margin % per demo item.
use crate::nucleo::{demo_items, diagnose};
pub fn grafico_svg() -> String {
    let r = diagnose(&demo_items()).unwrap();
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 380\"><rect width=\"900\" height=\"380\" fill=\"#171106\"/><text x=\"40\" y=\"48\" fill=\"#fff8ec\" font-family=\"sans-serif\" font-size=\"28\" font-weight=\"700\">ARA 1251 — margin % by item</text>");
    for (i, row) in r.rows.iter().enumerate() {
        let h = ((row.margin_pct.abs() / 60.0) * 220.0) as i64;
        let h = h.clamp(4, 240);
        let x = 90 + i as i64 * 190;
        let color = if row.margin_pct >= 0.0 { "#f5c518" } else { "#fb7185" };
        s += &format!("<rect x=\"{x}\" y=\"{}\" width=\"110\" height=\"{h}\" rx=\"10\" fill=\"{color}\"/><text x=\"{}\" y=\"330\" text-anchor=\"middle\" fill=\"#fff8ec\" font-family=\"sans-serif\" font-size=\"17\">{}</text><text x=\"{}\" y=\"{}\" text-anchor=\"middle\" fill=\"#f5c518\" font-family=\"sans-serif\" font-size=\"18\">{:.1}%</text>",
            300 - h, x + 55, row.name, x + 55, 286 - h, row.margin_pct);
    }
    s + "</svg>\n"
}
