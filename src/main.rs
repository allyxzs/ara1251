//! CLI: demo | diagnose FILE | grafico [PATH] | serve | --version
use ara1251::grafico::grafico_svg;
use ara1251::json;
use ara1251::nucleo::{demo_json, diagnose, items_from_json, to_json};
use ara1251::web::serve;

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|x| x == "--lang") {
        let lang = args.get(i + 1).cloned().unwrap_or_default();
        if !["en", "pt", "es"].contains(&lang.as_str()) {
            eprintln!("invalid --lang (en|pt|es)"); std::process::exit(2);
        }
        args.drain(i..=i + 1);
    }
    let cmd = args.first().map(String::as_str).unwrap_or("demo");
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" => println!("ara1251 1.0.0"),
            "demo" => println!("{}", demo_json()),
            "diagnose" => {
                let path = args.get(1).ok_or("usage: diagnose FILE")?;
                let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
                let v = json::parse(&raw)?;
                println!("{}", to_json(&diagnose(&items_from_json(&v)?)?));
            }
            "grafico" => {
                let path = args.get(1).map(String::as_str).unwrap_or("assets/grafico.svg");
                std::fs::write(path, grafico_svg()).map_err(|e| e.to_string())?;
                println!("{path}");
            }
            "serve" => serve().map_err(|e| e.to_string())?,
            _ => { eprintln!("usage: demo | diagnose FILE | grafico [PATH] | serve | --version");
                   std::process::exit(2); }
        }
        Ok(())
    })();
    if let Err(e) = result { eprintln!("error: {e}"); std::process::exit(1); }
}
