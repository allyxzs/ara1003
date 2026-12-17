use ara1003::grafico::chart_svg;
use ara1003::json::parse_reaches;
use ara1003::nucleo::{assess, demo_reaches, level, light, overall, summary_json, Reach};
use ara1003::web::PAGE;

#[test]
fn demo_ranking() {
    let s = assess(&demo_reaches()).unwrap();
    assert_eq!(s.count, 5);
    assert_eq!(s.worst, "Foz Serena");
    assert!(s.ranking[0].overall > s.ranking[4].overall);
    assert_eq!(s.ranking[0].dominant, "flood");
    assert!(s.ranking[0].actions.contains(&"inspect_dikes"));
}

#[test]
fn levels_and_lights() {
    assert_eq!(level(8.0), "critical");
    assert_eq!(level(6.0), "high");
    assert_eq!(level(4.0), "moderate");
    assert_eq!(level(1.0), "low");
    assert_eq!(light(7.5), "red");
    assert_eq!(light(5.0), "amber");
    assert_eq!(light(2.0), "green");
}

#[test]
fn weighted_overall() {
    let r = Reach { name: "x".into(), flood: 10.0, erosion: 0.0, pollution: 0.0, drought: 0.0 };
    assert_eq!(overall(&r), 3.5);
}

#[test]
fn errors() {
    assert!(assess(&[]).is_err());
    let bad = vec![Reach { name: "x".into(), flood: 11.0, erosion: 0.0, pollution: 0.0, drought: 0.0 }];
    assert!(assess(&bad).is_err());
    assert!(parse_reaches("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/trechos.json").unwrap();
    let reaches = parse_reaches(&raw).unwrap();
    assert_eq!(reaches.len(), 5);
    let s = assess(&reaches).unwrap();
    assert!(summary_json(&s).contains("\"worst\":\"Foz Serena\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_reaches()), chart_svg(&demo_reaches()));
    assert!(chart_svg(&demo_reaches()).contains("Foz Serena"));
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1003-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in ["title", "subtitle", "matrix", "ranking", "analyze", "limits", "flood"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
