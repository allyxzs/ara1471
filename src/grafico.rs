use crate::nucleo::{track, Project};

/// Progress-to-goal bars per project, deterministic byte-for-byte.
pub fn chart_svg(projects: &[Project]) -> String {
    let s = track(projects).expect("demo projects are valid");
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 520\" role=\"img\" aria-label=\"Citizen science progress by project\">\n");
    out.push_str("<rect width=\"880\" height=\"520\" fill=\"#170812\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#fdf2f8\">ARA 1471 — Progress to goal by project (%)</text>\n");
    for (i, t) in s.ranking.iter().enumerate() {
        let y = 82 + i * 68;
        let w = t.progress_pct.min(100.0) / 100.0 * 400.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#fbcfe8\">{}</text>",
            y + 22,
            t.name
        ));
        out.push_str(&format!(
            "<rect x=\"300\" y=\"{}\" width=\"400\" height=\"32\" rx=\"16\" fill=\"#3b1226\"/>",
            y
        ));
        out.push_str(&format!(
            "<rect x=\"300\" y=\"{}\" width=\"{:.1}\" height=\"32\" rx=\"16\" fill=\"#f472b6\"/>",
            y, w
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{:.1}% · {} badges</text>\n",
            712.0,
            y + 22,
            t.progress_pct,
            t.badges.len()
        ));
    }
    out.push_str(&format!(
        "<text x=\"40\" y=\"500\" font-family=\"monospace\" font-size=\"15\" fill=\"#f9a8d4\">{} contributions · {} volunteers · {:.1}% overall · {} badges earned</text>\n",
        s.total_contributions, s.total_volunteers, s.overall_pct, s.badges_earned
    ));
    out.push_str("</svg>\n");
    out
}
