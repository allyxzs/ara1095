use ara1095::grafico::chart_svg;
use ara1095::json::parse_beds;
use ara1095::nucleo::{alerts_for, demo_beds, health, monitor, status, summary_json, Bed};
use ara1095::web::PAGE;

#[test]
fn demo_summary() {
    let s = monitor(&demo_beds()).unwrap();
    assert_eq!(s.count, 6);
    assert_eq!(s.neediest, "Lettuce Rows");
    assert_eq!(s.total_harvest_kg, 45.0);
    assert_eq!(s.harvest_soon, 2);
    assert!(s.alert_count >= 6);
    assert!(s.beds[0].health < s.beds[5].health);
}

#[test]
fn health_and_status() {
    let good = Bed { name: "x".into(), crop: "y".into(), moisture: 60.0, temp_c: 24.0, harvest_kg: 1.0, days_to_harvest: 10, pests: 0.0 };
    assert_eq!(health(&good), 100.0);
    assert_eq!(status(90.0), "thriving");
    assert_eq!(status(70.0), "stable");
    assert_eq!(status(50.0), "attention");
    assert_eq!(status(10.0), "critical");
}

#[test]
fn alerts() {
    let dry = Bed { name: "x".into(), crop: "y".into(), moisture: 20.0, temp_c: 36.0, harvest_kg: 1.0, days_to_harvest: -1, pests: 8.0 };
    let a = alerts_for(&dry);
    for x in ["dry_soil", "heat_stress", "pests_high", "harvest_overdue"] { assert!(a.contains(&x)); }
    let wet = Bed { moisture: 92.0, temp_c: 8.0, days_to_harvest: 3, ..dry.clone() };
    let a = alerts_for(&wet);
    assert!(a.contains(&"waterlogged") && a.contains(&"cold_stress") && a.contains(&"harvest_soon"));
}

#[test]
fn errors() {
    assert!(monitor(&[]).is_err());
    let bad = vec![Bed { name: "x".into(), crop: "y".into(), moisture: 101.0, temp_c: 20.0, harvest_kg: 1.0, days_to_harvest: 1, pests: 0.0 }];
    assert!(monitor(&bad).is_err());
    assert!(parse_beds("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/canteiros.json").unwrap();
    let beds = parse_beds(&raw).unwrap();
    assert_eq!(beds.len(), 6);
    let s = monitor(&beds).unwrap();
    assert!(summary_json(&s).contains("\"neediest\":\"Lettuce Rows\""));
    assert!(summary_json(&s).contains("\"agent\":\"ara1095\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_beds()), chart_svg(&demo_beds()));
    assert!(chart_svg(&demo_beds()).contains("Lettuce Rows"));
    assert!(chart_svg(&demo_beds()).contains("#3ddc84"));
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1095-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "#3ddc84"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in ["title", "subtitle", "beds", "analyze", "limits", "moisture", "dry_soil", "harvest_soon"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png", "assets/grafico.svg", "10950"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
