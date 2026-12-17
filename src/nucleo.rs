//! Core of ARA 1003 River Guardian: risk matrix and prevention plan per reach.

#[derive(Debug, Clone, PartialEq)]
pub struct Reach {
    pub name: String,
    pub flood: f64,
    pub erosion: f64,
    pub pollution: f64,
    pub drought: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assessment {
    pub name: String,
    pub flood: f64,
    pub erosion: f64,
    pub pollution: f64,
    pub drought: f64,
    pub overall: f64,
    pub level: &'static str, // low|moderate|high|critical
    pub dominant: &'static str,
    pub actions: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean_overall: f64,
    pub critical: usize,
    pub worst: String,
    pub ranking: Vec<Assessment>,
}

pub fn overall(r: &Reach) -> f64 {
    round2(r.flood * 0.35 + r.erosion * 0.25 + r.pollution * 0.25 + r.drought * 0.15)
}

pub fn level(score: f64) -> &'static str {
    if score >= 7.5 {
        "critical"
    } else if score >= 5.5 {
        "high"
    } else if score >= 3.0 {
        "moderate"
    } else {
        "low"
    }
}

/// Traffic light for a single risk score.
pub fn light(score: f64) -> &'static str {
    if score >= 7.0 {
        "red"
    } else if score >= 4.0 {
        "amber"
    } else {
        "green"
    }
}

pub fn dominant(r: &Reach) -> &'static str {
    let mut best = ("flood", r.flood);
    for cand in [("erosion", r.erosion), ("pollution", r.pollution), ("drought", r.drought)] {
        if cand.1 > best.1 {
            best = cand;
        }
    }
    best.0
}

pub fn actions_for(dominant: &str) -> Vec<&'static str> {
    match dominant {
        "flood" => vec!["inspect_dikes", "clear_drains", "alert_residents"],
        "erosion" => vec!["plant_riparian", "stabilize_banks", "monitor_cracks"],
        "pollution" => vec!["trace_sources", "sample_water", "notify_authority"],
        _ => vec!["save_water", "protect_springs", "plan_rationing"],
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn assess(reaches: &[Reach]) -> Result<Summary, String> {
    if reaches.is_empty() {
        return Err("no reaches".into());
    }
    let mut ranking = Vec::new();
    for r in reaches {
        if r.name.is_empty() {
            return Err("reach without name".into());
        }
        for v in [r.flood, r.erosion, r.pollution, r.drought] {
            if !(0.0..=10.0).contains(&v) {
                return Err(format!("score out of 0..10 in {}", r.name));
            }
        }
        let score = overall(r);
        let dom = dominant(r);
        ranking.push(Assessment {
            name: r.name.clone(),
            flood: r.flood,
            erosion: r.erosion,
            pollution: r.pollution,
            drought: r.drought,
            overall: score,
            level: level(score),
            dominant: dom,
            actions: actions_for(dom),
        });
    }
    ranking.sort_by(|a, b| b.overall.partial_cmp(&a.overall).unwrap());
    let mean = round2(ranking.iter().map(|a| a.overall).sum::<f64>() / ranking.len() as f64);
    Ok(Summary {
        count: ranking.len(),
        mean_overall: mean,
        critical: ranking.iter().filter(|a| a.level == "critical" || a.level == "high").count(),
        worst: ranking[0].name.clone(),
        ranking,
    })
}

pub fn demo_reaches() -> Vec<Reach> {
    vec![
        Reach { name: "Foz Serena".into(), flood: 8.4, erosion: 6.1, pollution: 7.2, drought: 2.0 },
        Reach { name: "Bridge km 42".into(), flood: 7.1, erosion: 5.4, pollution: 4.8, drought: 2.9 },
        Reach { name: "Porto Baixo".into(), flood: 5.6, erosion: 4.2, pollution: 6.8, drought: 3.4 },
        Reach { name: "Upper Verde".into(), flood: 2.8, erosion: 3.1, pollution: 1.9, drought: 4.6 },
        Reach { name: "Cachoeira Alta".into(), flood: 1.9, erosion: 5.9, pollution: 1.2, drought: 5.8 },
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|a| {
            let acts: Vec<String> = a.actions.iter().map(|x| format!("\"{}\"", x)).collect();
            format!(
                "{{\"reach\":\"{}\",\"flood\":{},\"erosion\":{},\"pollution\":{},\"drought\":{},\"overall\":{},\"level\":\"{}\",\"dominant\":\"{}\",\"actions\":[{}]}}",
                crate::json::escape(&a.name), a.flood, a.erosion, a.pollution, a.drought,
                a.overall, a.level, a.dominant, acts.join(",")
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1003\",\"date\":\"2026-12-17\",\"count\":{},\"mean_overall\":{},\"high_or_critical\":{},\"worst\":\"{}\",\"ranking\":[{}]}}",
        s.count, s.mean_overall, s.critical, crate::json::escape(&s.worst), items.join(",")
    )
}
