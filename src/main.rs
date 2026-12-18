use ara1471::grafico::chart_svg;
use ara1471::json::parse_projects;
use ara1471::nucleo::{demo_projects, summary_json, track, Summary};
use ara1471::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1471 — Céu da Ciência Cidadã (demo, 2026-12-18)",
        "es" => "ARA 1471 — Cielo de Ciencia Ciudadana (demo, 2026-12-18)",
        _ => "ARA 1471 — Citizen Science Sky (demo, 2026-12-18)",
    };
    println!("{}", title);
    for t in &s.ranking {
        let eta = match t.eta_days {
            Some(0) => "goal reached".to_string(),
            Some(d) => format!("{} days to goal", d),
            None => "no pace yet".to_string(),
        };
        let next = match t.next_badge {
            Some(b) => format!("next badge {} in {}", b, t.to_next_badge),
            None => "all badges earned".to_string(),
        };
        println!(
            "- {:<26} {:>6.1}% {:<9} {}/{} contributions · {} left · {} · {} volunteers · {:.0}h · badges [{}] · {}",
            t.name,
            t.progress_pct,
            t.level,
            t.contributions,
            t.goal,
            t.remaining,
            eta,
            t.volunteers,
            t.hours,
            t.badges.join(", "),
            next
        );
    }
    println!(
        "{} projects · {} contributions of {} ({:.1}% overall) · {} volunteers · {:.0} hours · {} completed · {} badges earned",
        s.count,
        s.total_contributions,
        s.total_goal,
        s.overall_pct,
        s.total_volunteers,
        s.total_hours,
        s.completed,
        s.badges_earned
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:14710").expect("bind 127.0.0.1:14710");
    println!("ARA 1471 Citizen Science Sky at http://127.0.0.1:14710");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1471\",\"porta\":14710}",
            );
        } else if first.starts_with("GET /api/demo") {
            let s = track(&demo_projects()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/track") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_projects(body).and_then(|p| track(&p)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", e),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1471 1.0.0"),
        "demo" => show(&track(&demo_projects()).unwrap(), lang),
        "track" | "acompanhar" => {
            let path = args.get(1).expect("usage: ara1471 track exemplo/projects.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let projects = parse_projects(&raw).expect("parse projects");
            show(&track(&projects).expect("track"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_projects())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | track <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
