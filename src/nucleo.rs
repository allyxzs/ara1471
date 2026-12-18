//! Core of ARA 1471 Citizen Science Sky: track citizen-science astronomy
//! projects — progress to goal, ETA, volunteer badges by contribution
//! thresholds, levels, totals and ranking.

#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    pub name: String,
    pub category: String,
    pub contributions: u64,
    pub goal: u64,
    pub volunteers: u64,
    pub hours: f64,
    pub per_day: f64,
}

/// Volunteer badge thresholds (contributions needed, badge key).
pub const BADGES: [(u64, &str); 6] = [
    (100, "stargazer"),
    (500, "observer"),
    (1_000, "classifier"),
    (5_000, "hunter"),
    (10_000, "veteran"),
    (50_000, "legend"),
];

#[derive(Debug, Clone, PartialEq)]
pub struct Tracked {
    pub name: String,
    pub category: String,
    pub contributions: u64,
    pub goal: u64,
    pub volunteers: u64,
    pub hours: f64,
    pub per_day: f64,
    pub progress_pct: f64,
    pub remaining: u64,
    /// Estimated days to goal at the current pace; None when pace is zero
    /// and the goal is not reached yet. Some(0) when already complete.
    pub eta_days: Option<u64>,
    pub level: &'static str, // seeded|starting|active|advanced|completed
    pub badges: Vec<&'static str>,
    pub next_badge: Option<&'static str>,
    pub next_threshold: Option<u64>,
    pub to_next_badge: u64,
    pub per_volunteer: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub total_contributions: u64,
    pub total_goal: u64,
    pub total_volunteers: u64,
    pub total_hours: f64,
    pub total_per_day: f64,
    pub overall_pct: f64,
    pub completed: usize,
    pub badges_earned: usize,
    pub per_volunteer: f64,
    pub ranking: Vec<Tracked>,
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn progress_pct(contributions: u64, goal: u64) -> f64 {
    if goal == 0 {
        return 0.0;
    }
    round1(contributions as f64 / goal as f64 * 100.0)
}

pub fn level(pct: f64) -> &'static str {
    if pct >= 100.0 {
        "completed"
    } else if pct >= 75.0 {
        "advanced"
    } else if pct >= 40.0 {
        "active"
    } else if pct >= 10.0 {
        "starting"
    } else {
        "seeded"
    }
}

pub fn badges_for(contributions: u64) -> Vec<&'static str> {
    BADGES
        .iter()
        .filter(|(threshold, _)| contributions >= *threshold)
        .map(|(_, key)| *key)
        .collect()
}

pub fn next_badge(contributions: u64) -> Option<(u64, &'static str)> {
    BADGES.iter().copied().find(|(threshold, _)| contributions < *threshold)
}

pub fn eta_days(remaining: u64, per_day: f64) -> Option<u64> {
    if remaining == 0 {
        Some(0)
    } else if per_day <= 0.0 {
        None
    } else {
        Some((remaining as f64 / per_day).ceil() as u64)
    }
}

pub fn track(projects: &[Project]) -> Result<Summary, String> {
    if projects.is_empty() {
        return Err("no projects".into());
    }
    let mut ranking = Vec::new();
    for p in projects {
        if p.name.trim().is_empty() {
            return Err("project without name".into());
        }
        if p.category.trim().is_empty() {
            return Err(format!("project without category: {}", p.name));
        }
        if p.goal == 0 {
            return Err(format!("goal must be positive in {}", p.name));
        }
        if p.hours < 0.0 || !p.hours.is_finite() {
            return Err(format!("hours must be >= 0 in {}", p.name));
        }
        if p.per_day < 0.0 || !p.per_day.is_finite() {
            return Err(format!("per_day must be >= 0 in {}", p.name));
        }
        let pct = progress_pct(p.contributions, p.goal);
        let remaining = p.goal.saturating_sub(p.contributions);
        let next = next_badge(p.contributions);
        ranking.push(Tracked {
            name: p.name.clone(),
            category: p.category.clone(),
            contributions: p.contributions,
            goal: p.goal,
            volunteers: p.volunteers,
            hours: round1(p.hours),
            per_day: round1(p.per_day),
            progress_pct: pct,
            remaining,
            eta_days: eta_days(remaining, p.per_day),
            level: level(pct),
            badges: badges_for(p.contributions),
            next_badge: next.map(|(_, k)| k),
            next_threshold: next.map(|(t, _)| t),
            to_next_badge: next.map(|(t, _)| t - p.contributions).unwrap_or(0),
            per_volunteer: if p.volunteers > 0 {
                round1(p.contributions as f64 / p.volunteers as f64)
            } else {
                0.0
            },
        });
    }
    ranking.sort_by(|a, b| {
        b.progress_pct
            .partial_cmp(&a.progress_pct)
            .unwrap()
            .then(b.contributions.cmp(&a.contributions))
            .then(a.name.cmp(&b.name))
    });
    let total_contributions: u64 = ranking.iter().map(|t| t.contributions).sum();
    let total_goal: u64 = ranking.iter().map(|t| t.goal).sum();
    let total_volunteers: u64 = ranking.iter().map(|t| t.volunteers).sum();
    Ok(Summary {
        count: ranking.len(),
        total_contributions,
        total_goal,
        total_volunteers,
        total_hours: round1(ranking.iter().map(|t| t.hours).sum()),
        total_per_day: round1(ranking.iter().map(|t| t.per_day).sum()),
        overall_pct: progress_pct(total_contributions, total_goal),
        completed: ranking.iter().filter(|t| t.level == "completed").count(),
        badges_earned: ranking.iter().map(|t| t.badges.len()).sum(),
        per_volunteer: if total_volunteers > 0 {
            round1(total_contributions as f64 / total_volunteers as f64)
        } else {
            0.0
        },
        ranking,
    })
}

/// Deterministic fictional demo (fixed reference date 2026-12-18).
pub fn demo_projects() -> Vec<Project> {
    let mk = |name: &str, category: &str, contributions, goal, volunteers, hours, per_day| Project {
        name: name.into(),
        category: category.into(),
        contributions,
        goal,
        volunteers,
        hours,
        per_day,
    };
    vec![
        mk("Galaxy Morphology Quest", "galaxies", 48_250, 60_000, 1_840, 9_650.0, 420.0),
        mk("Exoplanet Transit Hunt", "exoplanets", 12_780, 20_000, 920, 5_112.0, 135.0),
        mk("Asteroid Watch Patrol", "asteroids", 9_650, 10_000, 640, 2_895.0, 88.0),
        mk("Variable Star Log", "stars", 3_120, 8_000, 410, 1_248.0, 42.0),
        mk("Comet Tail Census", "comets", 640, 5_000, 180, 256.0, 15.0),
        mk("Nebula Sketch Archive", "nebulae", 25_400, 25_000, 1_150, 6_350.0, 0.0),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|t| {
            let badges: Vec<String> = t.badges.iter().map(|b| format!("\"{}\"", b)).collect();
            let eta = t.eta_days.map(|d| d.to_string()).unwrap_or_else(|| "null".into());
            let next_badge = t
                .next_badge
                .map(|b| format!("\"{}\"", b))
                .unwrap_or_else(|| "null".into());
            let next_threshold = t
                .next_threshold
                .map(|v| v.to_string())
                .unwrap_or_else(|| "null".into());
            format!(
                "{{\"name\":\"{}\",\"category\":\"{}\",\"contributions\":{},\"goal\":{},\"volunteers\":{},\"hours\":{},\"per_day\":{},\"progress_pct\":{},\"remaining\":{},\"eta_days\":{},\"level\":\"{}\",\"badges\":[{}],\"next_badge\":{},\"next_threshold\":{},\"to_next_badge\":{},\"per_volunteer\":{}}}",
                crate::json::escape(&t.name),
                crate::json::escape(&t.category),
                t.contributions,
                t.goal,
                t.volunteers,
                t.hours,
                t.per_day,
                t.progress_pct,
                t.remaining,
                eta,
                t.level,
                badges.join(","),
                next_badge,
                next_threshold,
                t.to_next_badge,
                t.per_volunteer
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1471\",\"date\":\"2026-12-18\",\"count\":{},\"total_contributions\":{},\"total_goal\":{},\"total_volunteers\":{},\"total_hours\":{},\"total_per_day\":{},\"overall_pct\":{},\"completed\":{},\"badges_earned\":{},\"per_volunteer\":{},\"ranking\":[{}]}}",
        s.count,
        s.total_contributions,
        s.total_goal,
        s.total_volunteers,
        round2(s.total_hours),
        round2(s.total_per_day),
        s.overall_pct,
        s.completed,
        s.badges_earned,
        s.per_volunteer,
        items.join(",")
    )
}
