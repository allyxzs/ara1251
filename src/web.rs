//! Local server (127.0.0.1 only) + trilingual page.
use std::io::{Read, Write};
use std::net::TcpListener;
use crate::json;
use crate::nucleo::{demo_json, diagnose, items_from_json, to_json};

pub const PORT: u16 = 12510;
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1251 — Pricing Consultant</title>
<style>
*{box-sizing:border-box}:root{--ac:#f5c518;--ac2:#ff8a00;--bg:#171106;--mut:#cbbfa8}
body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 10% -10%,#f5c51833,transparent),radial-gradient(820px 520px at 110% 110%,#ff8a002b,transparent),var(--bg);color:#fff8ec}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#fff8ec;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,var(--ac),var(--ac2));color:#1a1205}
h1{font-size:clamp(30px,5vw,54px);margin:20px 0 4px}.sub{color:var(--mut);max-width:780px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.tags{display:flex;flex-wrap:wrap;gap:16px}.tag{flex:1 1 200px;background:linear-gradient(145deg,rgba(245,197,24,.22),rgba(255,255,255,.05));border:2px dashed var(--ac);border-radius:8px 26px 26px 8px;padding:20px;position:relative}.tag:before{content:'';position:absolute;left:14px;top:50%;width:14px;height:14px;border-radius:50%;background:var(--bg);border:2px solid var(--ac)}.tag span{display:block;padding-left:26px;color:var(--mut)}.tag b{display:block;padding-left:26px;font-size:34px}.t0{transform:rotate(-2deg)}.t1{transform:rotate(1.5deg)}.t2{transform:rotate(-1deg)}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:14px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;overflow-wrap:anywhere}
.kpi small{color:var(--mut);display:block}.kpi b{font-size:clamp(24px,4vw,38px);color:var(--ac)}
.row{display:flex;flex-wrap:wrap;gap:8px 16px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;overflow-wrap:anywhere}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:rgba(0,0,0,.35);color:#fff8ec;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,var(--ac),var(--ac2));color:#1a1205;cursor:pointer;margin:12px 10px 0 0}
.note{color:var(--mut);font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1251</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><div class="hero tags"><div class="tag t0"><span data-i18n="hero1"></span><b id="hv0">–</b></div><div class="tag t1"><span data-i18n="hero2"></span><b id="hv1">–</b></div><div class="tag t2"><span data-i18n="hero3"></span><b id="hv2">–</b></div></div></section>
<section class="card"><h2 data-i18n="summary"></h2><div class="kpis" id="kpis"></div>
<h2 data-i18n="items"></h2><div id="rows"></div></section>
<section class="card"><h2 data-i18n="input"></h2><textarea id="input"></textarea><br>
<button class="btn" id="run" data-i18n="run"></button><button class="btn" id="demo" data-i18n="demo"></button>
<p id="msg" class="note"></p><p class="note" data-i18n="note"></p></section>
<p class="note" data-i18n="footer"></p></div>
<script>
const I18N={
en:{"title": "Pricing Consultant", "subtitle": "A pricing desk with neon-gold tags: it diagnoses margin bottlenecks, flags below-cost and thin-margin items, spots prices far above competitors and suggests a healthier price for every product — local and private.", "hero1": "Margin diagnosis", "hero2": "Bottlenecks first", "hero3": "Suggested price", "run": "Run with my data", "demo": "Load demo", "input": "Your data (JSON)", "result": "Result", "summary": "Summary", "items": "Items", "ok": "Updated locally.", "err": "Invalid JSON or values — check the example.", "note": "Honest limits: a local pricing organizer based on numbers you provide. It does not replace a pricing/finance professional, market research or official tax guidance.", "footer": "Local and private · 127.0.0.1 only · no cloud, no telemetry"},
pt:{"title": "Consultor de Preços", "subtitle": "Uma mesa de precificação com etiquetas douradas neon: diagnostica gargalos de margem, sinaliza itens abaixo do custo e de margem fina, detecta preços muito acima da concorrência e sugere um preço mais saudável para cada produto — local e privado.", "hero1": "Diagnóstico de margem", "hero2": "Gargalos primeiro", "hero3": "Preço sugerido", "run": "Executar com meus dados", "demo": "Carregar demo", "input": "Seus dados (JSON)", "result": "Resultado", "summary": "Resumo", "items": "Itens", "ok": "Atualizado localmente.", "err": "JSON ou valores inválidos — confira o exemplo.", "note": "Limites honestos: organizador local de preços a partir dos números que você fornece. Não substitui profissional de precificação/finanças, pesquisa de mercado nem orientação tributária oficial.", "footer": "Local e privado · só 127.0.0.1 · sem nuvem, sem telemetria"},
es:{"title": "Consultor de Precios", "subtitle": "Una mesa de precios con etiquetas doradas neón: diagnostica cuellos de botella de margen, marca artículos bajo costo y de margen fino, detecta precios muy por encima de la competencia y sugiere un precio más sano para cada producto — local y privado.", "hero1": "Diagnóstico de margen", "hero2": "Cuellos de botella primero", "hero3": "Precio sugerido", "run": "Ejecutar con mis datos", "demo": "Cargar demo", "input": "Tus datos (JSON)", "result": "Resultado", "summary": "Resumen", "items": "Artículos", "ok": "Actualizado localmente.", "err": "JSON o valores no válidos — revisa el ejemplo.", "note": "Límites honestos: organizador local de precios a partir de los números que aportas. No sustituye a un profesional de precios/finanzas, investigación de mercado ni orientación tributaria oficial.", "footer": "Local y privado · solo 127.0.0.1 · sin nube, sin telemetría"}};
let lang=localStorage.getItem("ara1251-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function fmt(v){return typeof v==="number"?(Math.round(v*100)/100).toLocaleString(lang==="pt"?"pt-BR":lang):String(v);}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const s=data.summary||{},items=data.items||data.scenarios||[];
 const entries=Object.entries(s);
 document.getElementById("kpis").innerHTML=entries.map(([k,v])=>'<div class="kpi"><small>'+k+'</small><b>'+fmt(v)+'</b></div>').join("");
 entries.slice(0,3).forEach(([k,v],i)=>{const e=document.getElementById("hv"+i); if(e)e.textContent=fmt(v);
   const d=document.getElementById("dial"+i); if(d&&typeof v==="number")d.style.background="conic-gradient(var(--ac) 0 "+Math.max(0,Math.min(100,v))+"%,rgba(255,255,255,.12) "+Math.max(0,Math.min(100,v))+"% 100%)";});
 document.getElementById("rows").innerHTML=items.map(it=>{const name=it.name||it.label||"";
   const rest=Object.entries(it).filter(([k])=>k!=="name"&&k!=="label").map(([k,v])=>k+": "+fmt(v)).join(" · ");
   return '<div class="row"><strong>'+name+'</strong><span>'+rest+'</span></div>';}).join("");
 if(data.tasks)document.getElementById("rows").innerHTML+=data.tasks.map(t=>'<div class="row"><span>'+t+'</span></div>').join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1251-lang",lang);apply();});
document.querySelectorAll("[data-slider]").forEach(s=>s.oninput=()=>{document.getElementById("so"+s.dataset.slider).textContent=s.value+"%";});
async function loadDemo(){const r=await fetch("/api/demo"); data=await r.json(); render();}
document.getElementById("demo").onclick=()=>loadDemo();
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/diagnose",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("input").value=JSON.stringify({"items": [{"name": "Notebook A5", "cost": 8.0, "price": 14.9, "units": 320, "competitor": 13.5}, {"name": "Gel pen", "cost": 2.4, "price": 2.2, "units": 900, "competitor": 3.0}, {"name": "Desk lamp", "cost": 42.0, "price": 89.9, "units": 75, "competitor": 64.9}]},null,2);
apply(); loadDemo();
</script></body></html>
"#;
pub fn health_json() -> String { format!("{{\"ok\":true,\"agente\":\"ara1251\",\"porta\":{PORT}}}") }

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {code} OK\r\nContent-Type: {ctype}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}
pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1251 Pricing Consultant at http://127.0.0.1:{PORT}");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { handle(&mut s); }
    }
    Ok(())
}
fn handle(stream: &mut std::net::TcpStream) {
    let mut buf = Vec::new(); let mut chunk = [0u8; 4096];
    let mut header_end = None; let mut content_length = 0usize;
    loop {
        match stream.read(&mut chunk) { Ok(0) => break, Ok(n) => buf.extend_from_slice(&chunk[..n]), Err(_) => return }
        if header_end.is_none() {
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                header_end = Some(pos + 4);
                let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                for line in head.lines() {
                    if let Some(v) = line.strip_prefix("content-length:") {
                        content_length = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(he) = header_end { if buf.len() >= he + content_length { break; } }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or(""); let body = parts.next().unwrap_or("");
    let mut it = head.split_whitespace();
    let (method, path) = (it.next().unwrap_or(""), it.next().unwrap_or(""));
    match (method, path) {
        ("GET", "/") => respond(stream, 200, "text/html", PAGE),
        ("GET", "/api/health") => respond(stream, 200, "application/json", &health_json()),
        ("GET", "/api/demo") => respond(stream, 200, "application/json", &demo_json()),
        ("POST", "/api/diagnose") => {
            let out = json::parse(body).and_then(|v| items_from_json(&v))
                .and_then(|items| diagnose(&items)).map(|r| to_json(&r));
            match out {
                Ok(j) => respond(stream, 200, "application/json", &j),
                Err(e) => respond(stream, 400, "application/json",
                    &format!("{{\"error\":\"{}\"}}", json::escape(&e))),
            }
        }
        _ => respond(stream, 404, "application/json", "{\"error\":\"not found\"}"),
    }
}
