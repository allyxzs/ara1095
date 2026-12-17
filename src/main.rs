use ara1095::grafico::chart_svg;
use ara1095::json::parse_beds;
use ara1095::nucleo::{demo_beds, monitor, summary_json, Summary};
use ara1095::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1095 — Monitor de Agricultura Urbana (demo, 2026-12-17)",
        "es" => "ARA 1095 — Monitor de Agricultura Urbana (demo, 2026-12-17)",
        _ => "ARA 1095 — Urban Agriculture Monitor (demo, 2026-12-17)",
    };
    println!("{}", title);
    for a in &s.beds {
        println!(
            "- {:<16} {:<14} health {:>6.2} {:<10} moisture {:.0}% temp {:.0}C harvest {:.1}kg in {}d pests {:.0}/10 alerts [{}]",
            a.name, a.crop, a.health, a.status, a.moisture, a.temp_c, a.harvest_kg,
            a.days_to_harvest, a.pests, a.alerts.join(", ")
        );
    }
    println!("{} beds · mean health {:.2} · harvest {:.1} kg · {} alerts · {} harvest <=7d · neediest {}",
        s.count, s.mean_health, s.total_harvest_kg, s.alert_count, s.harvest_soon, s.neediest);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:10950").expect("bind 127.0.0.1:10950");
    println!("ARA 1095 Urban Agriculture Monitor at http://127.0.0.1:10950");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1095\",\"porta\":10950}");
        } else if first.starts_with("GET /api/demo") {
            let s = monitor(&demo_beds()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/monitor") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_beds(body).and_then(|b| monitor(&b)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1095 1.0.0"),
        "demo" => show(&monitor(&demo_beds()).unwrap(), lang),
        "monitor" | "monitorar" => {
            let path = args.get(1).expect("usage: ara1095 monitor exemplo/canteiros.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let beds = parse_beds(&raw).expect("parse beds");
            show(&monitor(&beds).expect("monitor"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_beds())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | monitor <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
