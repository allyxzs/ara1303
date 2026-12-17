
use ara1303::grafico::grafico_svg;
use ara1303::nucleo::{explore_json, DEMO_JSON};
use ara1303::web::serve;
fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|x| !x.starts_with("--lang")).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let run = || -> Result<(), String> {
        match cmd {
            "--version" | "version" => println!("ara1303 1.0.0"),
            "demo" => println!("{}", explore_json(DEMO_JSON)?),
            "explore" => {
                let path = args.get(1).ok_or("usage: ara1303 explore <file.json>")?;
                let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
                println!("{}", explore_json(&text)?);
            }
            "grafico" => {
                let svg = grafico_svg();
                if let Some(path) = args.get(1) { std::fs::write(path, svg).map_err(|e| e.to_string())?; }
                else { print!("{svg}"); }
            }
            "serve" => serve().map_err(|e| e.to_string())?,
            _ => return Err("usage: ara1303 [demo|explore <file.json>|grafico [path]|serve|--version] [--lang en|pt|es]".into()),
        }
        Ok(())
    };
    if let Err(e) = run() { eprintln!("error: {e}"); std::process::exit(1); }
}
