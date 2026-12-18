use ara1471::grafico::chart_svg;
use ara1471::json::parse_projects;
use ara1471::nucleo::{
    badges_for, demo_projects, eta_days, level, next_badge, progress_pct, summary_json, track,
    Project,
};
use ara1471::web::PAGE;
use std::collections::BTreeSet;

#[test]
fn demo_ranking_and_totals() {
    let s = track(&demo_projects()).unwrap();
    assert_eq!(s.count, 6);
    assert_eq!(s.ranking[0].name, "Nebula Sketch Archive");
    assert_eq!(s.ranking[0].progress_pct, 101.6);
    assert_eq!(s.ranking[0].level, "completed");
    assert_eq!(s.ranking[5].name, "Comet Tail Census");
    assert_eq!(s.total_contributions, 99_840);
    assert_eq!(s.total_goal, 128_000);
    assert_eq!(s.total_volunteers, 5_140);
    assert_eq!(s.total_hours, 25_511.0);
    assert_eq!(s.overall_pct, 78.0);
    assert_eq!(s.completed, 1);
    assert_eq!(s.badges_earned, 24);
}

#[test]
fn progress_remaining_eta() {
    assert_eq!(progress_pct(1, 4), 25.0);
    assert_eq!(progress_pct(0, 10), 0.0);
    assert_eq!(eta_days(0, 0.0), Some(0));
    assert_eq!(eta_days(100, 0.0), None);
    assert_eq!(eta_days(101, 50.0), Some(3));
    let s = track(&demo_projects()).unwrap();
    let galaxy = s.ranking.iter().find(|t| t.name.starts_with("Galaxy")).unwrap();
    assert_eq!(galaxy.remaining, 11_750);
    assert_eq!(galaxy.eta_days, Some(28));
    let asteroid = s.ranking.iter().find(|t| t.name.starts_with("Asteroid")).unwrap();
    assert_eq!(asteroid.eta_days, Some(4));
}

#[test]
fn badges_and_levels() {
    assert!(badges_for(99).is_empty());
    assert_eq!(badges_for(100), vec!["stargazer"]);
    assert_eq!(badges_for(9_650).len(), 4);
    assert_eq!(badges_for(50_000).len(), 6);
    assert_eq!(next_badge(48_250), Some((50_000, "legend")));
    assert_eq!(next_badge(50_000), None);
    assert_eq!(level(101.6), "completed");
    assert_eq!(level(80.4), "advanced");
    assert_eq!(level(63.9), "active");
    assert_eq!(level(39.0), "starting");
    assert_eq!(level(12.8), "starting");
    assert_eq!(level(5.0), "seeded");
    let s = track(&demo_projects()).unwrap();
    let galaxy = s.ranking.iter().find(|t| t.name.starts_with("Galaxy")).unwrap();
    assert_eq!(galaxy.next_badge, Some("legend"));
    assert_eq!(galaxy.to_next_badge, 1_750);
}

#[test]
fn errors() {
    assert!(track(&[]).is_err());
    let bad_goal = vec![Project {
        name: "x".into(),
        category: "stars".into(),
        contributions: 1,
        goal: 0,
        volunteers: 1,
        hours: 1.0,
        per_day: 1.0,
    }];
    assert!(track(&bad_goal).is_err());
    let bad_hours = vec![Project { hours: -1.0, goal: 10, ..bad_goal[0].clone() }];
    assert!(track(&bad_hours).is_err());
    assert!(parse_projects("{}").is_err());
    assert!(parse_projects(
        "{\"projects\":[{\"name\":\"x\",\"category\":\"stars\",\"contributions\":-1,\"goal\":10,\"volunteers\":1,\"hours\":1,\"per_day\":1}]}"
    )
    .is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/projects.json").unwrap();
    let projects = parse_projects(&raw).unwrap();
    assert_eq!(projects.len(), 6);
    let s = track(&projects).unwrap();
    let json = summary_json(&s);
    assert!(json.contains("\"agent\":\"ara1471\""));
    assert!(json.contains("\"total_contributions\":99840"));
    assert!(json.contains("\"next_badge\":\"legend\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_projects()), chart_svg(&demo_projects()));
    assert!(chart_svg(&demo_projects()).contains("Galaxy Morphology Quest"));
    assert!(chart_svg(&demo_projects()).contains("#f472b6"));
}

fn dict_keys(section: &str) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    let bytes: Vec<char> = section.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '{' || bytes[i] == ',' {
            let mut j = i + 1;
            let mut key = String::new();
            while j < bytes.len() && (bytes[j].is_ascii_lowercase() || bytes[j] == '_') {
                key.push(bytes[j]);
                j += 1;
            }
            if !key.is_empty() && j + 1 < bytes.len() && bytes[j] == ':' && bytes[j + 1] == '"' {
                keys.insert(key);
            }
        }
        i += 1;
    }
    keys
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{",
        "pt:{",
        "es:{",
        "localStorage",
        "ara1471-lang",
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
        "#f472b6",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    let en = PAGE.split("en:{").nth(1).unwrap().split("},\npt:{").next().unwrap();
    let pt = PAGE.split("pt:{").nth(1).unwrap().split("},\nes:{").next().unwrap();
    let es = PAGE.split("es:{").nth(1).unwrap().split("}};").next().unwrap();
    let (ken, kpt, kes) = (dict_keys(en), dict_keys(pt), dict_keys(es));
    assert!(ken.len() >= 40, "only {} en keys", ken.len());
    assert_eq!(ken, kpt, "en/pt key sets differ");
    assert_eq!(ken, kes, "en/es key sets differ");
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png", "assets/grafico.svg", "14710"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
