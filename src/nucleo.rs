//! Core: margin diagnosis per item.
use crate::json::{escape, Value};

pub struct Item { pub name: String, pub cost: f64, pub price: f64, pub units: f64, pub competitor: f64 }
pub struct Row { pub name: String, pub margin_pct: f64, pub markup_pct: f64, pub contribution: f64,
                 pub status: &'static str, pub suggestion: &'static str, pub suggested_price: f64 }
pub struct Result { pub rows: Vec<Row>, pub avg_margin_pct: f64, pub total_contribution: f64,
                    pub critical: usize, pub thin: usize, pub healthy: usize }

pub fn demo_items() -> Vec<Item> {
    vec![
        Item { name: "Notebook A5".into(), cost: 8.0, price: 14.9, units: 320.0, competitor: 13.5 },
        Item { name: "Gel pen".into(), cost: 2.4, price: 2.2, units: 900.0, competitor: 3.0 },
        Item { name: "Desk lamp".into(), cost: 42.0, price: 89.9, units: 75.0, competitor: 64.9 },
        Item { name: "Mug".into(), cost: 11.0, price: 12.9, units: 210.0, competitor: 12.5 },
    ]
}
fn r2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }

pub fn diagnose(items: &[Item]) -> std::result::Result<Result, String> {
    if items.is_empty() { return Err("items must be a non-empty list".into()); }
    let mut rows = Vec::new();
    let (mut margin_sum, mut total, mut critical, mut thin, mut healthy) = (0.0, 0.0, 0, 0, 0);
    for it in items {
        if it.name.is_empty() || it.cost < 0.0 || it.price <= 0.0 || it.units < 0.0 || it.competitor < 0.0 {
            return Err("each item needs name, cost >= 0, price > 0, units/competitor >= 0".into());
        }
        let margin = (it.price - it.cost) / it.price * 100.0;
        let markup = if it.cost > 0.0 { (it.price - it.cost) / it.cost * 100.0 } else { 0.0 };
        let contribution = (it.price - it.cost) * it.units;
        let (status, suggestion) = if it.price < it.cost { critical += 1; ("critical", "raise-price-or-cut-cost") }
            else if margin < 15.0 { thin += 1; ("thin", "raise-price-or-bundle") }
            else if it.competitor > 0.0 && it.price > it.competitor * 1.10 { ("premium-risk", "justify-premium-or-match") }
            else { healthy += 1; ("healthy", "keep-and-monitor") };
        margin_sum += margin; total += contribution;
        rows.push(Row { name: it.name.clone(), margin_pct: r2(margin), markup_pct: r2(markup),
            contribution: r2(contribution), status, suggestion,
            suggested_price: r2(it.cost / 0.70) });
    }
    Ok(Result { avg_margin_pct: r2(margin_sum / items.len() as f64),
        total_contribution: r2(total), critical, thin, healthy, rows })
}

pub fn items_from_json(v: &Value) -> std::result::Result<Vec<Item>, String> {
    let arr = v.get("items").and_then(Value::as_arr).ok_or("items must be a list")?;
    arr.iter().map(|it| {
        let num = |k: &str| it.get(k).and_then(Value::as_f64).ok_or_else(|| format!("{k} must be a number"));
        Ok(Item { name: it.get("name").and_then(Value::as_str).ok_or("name must be a string")?.to_string(),
            cost: num("cost")?, price: num("price")?, units: num("units")?,
            competitor: it.get("competitor").and_then(Value::as_f64).unwrap_or(0.0) })
    }).collect()
}

pub fn to_json(r: &Result) -> String {
    let rows: Vec<String> = r.rows.iter().map(|row| format!(
        "{{\"name\":\"{}\",\"marginPct\":{:.2},\"markupPct\":{:.2},\"contribution\":{:.2},\"status\":\"{}\",\"suggestion\":\"{}\",\"suggestedPrice\":{:.2}}}",
        escape(&row.name), row.margin_pct, row.markup_pct, row.contribution, row.status, row.suggestion, row.suggested_price)).collect();
    format!("{{\"summary\":{{\"avgMarginPct\":{:.2},\"totalContribution\":{:.2},\"critical\":{},\"thin\":{},\"healthy\":{}}},\"items\":[{}]}}",
        r.avg_margin_pct, r.total_contribution, r.critical, r.thin, r.healthy, rows.join(","))
}
pub fn demo_json() -> String { to_json(&diagnose(&demo_items()).unwrap()) }
