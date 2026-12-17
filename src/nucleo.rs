//! Core of ARA 1095 Urban Agriculture Monitor: garden-bed health and alerts.

#[derive(Debug, Clone, PartialEq)]
pub struct Bed {
    pub name: String,
    pub crop: String,
    pub moisture: f64,       // soil moisture %
    pub temp_c: f64,         // air temperature °C
    pub harvest_kg: f64,     // expected/ready harvest kg
    pub days_to_harvest: i64,
    pub pests: f64,          // pest pressure 0..10
}

#[derive(Debug, Clone, PartialEq)]
pub struct BedStatus {
    pub name: String,
    pub crop: String,
    pub moisture: f64,
    pub temp_c: f64,
    pub harvest_kg: f64,
    pub days_to_harvest: i64,
    pub pests: f64,
    pub health: f64, // 0..100
    pub status: &'static str, // thriving|stable|attention|critical
    pub alerts: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean_health: f64,
    pub total_harvest_kg: f64,
    pub alert_count: usize,
    pub harvest_soon: usize,
    pub neediest: String,
    pub beds: Vec<BedStatus>, // sorted by health ascending (neediest first)
}

fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }
fn clamp(v: f64, lo: f64, hi: f64) -> f64 { v.max(lo).min(hi) }

/// Health 0..100: moisture (ideal 45..75) 40pts, temperature (18..30) 30pts, pests 30pts.
pub fn health(b: &Bed) -> f64 {
    let moisture_pts = if (45.0..=75.0).contains(&b.moisture) {
        40.0
    } else if b.moisture < 45.0 {
        clamp(40.0 - (45.0 - b.moisture) * 1.2, 0.0, 40.0)
    } else {
        clamp(40.0 - (b.moisture - 75.0) * 1.6, 0.0, 40.0)
    };
    let temp_pts = if (18.0..=30.0).contains(&b.temp_c) {
        30.0
    } else if b.temp_c < 18.0 {
        clamp(30.0 - (18.0 - b.temp_c) * 2.0, 0.0, 30.0)
    } else {
        clamp(30.0 - (b.temp_c - 30.0) * 2.5, 0.0, 30.0)
    };
    let pest_pts = clamp(30.0 - b.pests * 3.0, 0.0, 30.0);
    round2(moisture_pts + temp_pts + pest_pts)
}

pub fn status(score: f64) -> &'static str {
    if score >= 85.0 { "thriving" } else if score >= 65.0 { "stable" }
    else if score >= 45.0 { "attention" } else { "critical" }
}

pub fn alerts_for(b: &Bed) -> Vec<&'static str> {
    let mut a = Vec::new();
    if b.moisture < 35.0 { a.push("dry_soil"); }
    if b.moisture > 85.0 { a.push("waterlogged"); }
    if b.temp_c > 33.0 { a.push("heat_stress"); }
    if b.temp_c < 12.0 { a.push("cold_stress"); }
    if b.pests >= 6.0 { a.push("pests_high"); }
    if (0..=7).contains(&b.days_to_harvest) { a.push("harvest_soon"); }
    if b.days_to_harvest < 0 { a.push("harvest_overdue"); }
    a
}

pub fn monitor(beds: &[Bed]) -> Result<Summary, String> {
    if beds.is_empty() { return Err("no beds".into()); }
    let mut out = Vec::new();
    for b in beds {
        if b.name.is_empty() || b.crop.is_empty() { return Err("bed without name/crop".into()); }
        if !(0.0..=100.0).contains(&b.moisture) { return Err(format!("moisture out of 0..100 in {}", b.name)); }
        if !(-10.0..=50.0).contains(&b.temp_c) { return Err(format!("temp_c out of -10..50 in {}", b.name)); }
        if b.harvest_kg < 0.0 || b.harvest_kg > 100000.0 { return Err(format!("harvest_kg invalid in {}", b.name)); }
        if !(-30..=365).contains(&b.days_to_harvest) { return Err(format!("days_to_harvest out of -30..365 in {}", b.name)); }
        if !(0.0..=10.0).contains(&b.pests) { return Err(format!("pests out of 0..10 in {}", b.name)); }
        let h = health(b);
        out.push(BedStatus {
            name: b.name.clone(), crop: b.crop.clone(), moisture: b.moisture,
            temp_c: b.temp_c, harvest_kg: b.harvest_kg,
            days_to_harvest: b.days_to_harvest, pests: b.pests,
            health: h, status: status(h), alerts: alerts_for(b),
        });
    }
    out.sort_by(|a, b| a.health.partial_cmp(&b.health).unwrap());
    Ok(Summary {
        count: out.len(),
        mean_health: round2(out.iter().map(|x| x.health).sum::<f64>() / out.len() as f64),
        total_harvest_kg: round2(out.iter().map(|x| x.harvest_kg).sum()),
        alert_count: out.iter().map(|x| x.alerts.len()).sum(),
        harvest_soon: out.iter().filter(|x| (0..=7).contains(&x.days_to_harvest)).count(),
        neediest: out[0].name.clone(),
        beds: out,
    })
}

pub fn demo_beds() -> Vec<Bed> {
    vec![
        Bed { name: "Rooftop A".into(), crop: "Tomatoes".into(), moisture: 62.0, temp_c: 26.0, harvest_kg: 12.5, days_to_harvest: 4, pests: 2.0 },
        Bed { name: "Lettuce Rows".into(), crop: "Lettuce".into(), moisture: 28.0, temp_c: 34.0, harvest_kg: 8.0, days_to_harvest: 2, pests: 5.0 },
        Bed { name: "Herb Spiral".into(), crop: "Basil & mint".into(), moisture: 55.0, temp_c: 24.0, harvest_kg: 3.2, days_to_harvest: 9, pests: 1.0 },
        Bed { name: "Pepper Terrace".into(), crop: "Peppers".into(), moisture: 88.0, temp_c: 29.0, harvest_kg: 6.4, days_to_harvest: 14, pests: 7.0 },
        Bed { name: "Carrot Boxes".into(), crop: "Carrots".into(), moisture: 48.0, temp_c: 21.0, harvest_kg: 9.8, days_to_harvest: -2, pests: 3.0 },
        Bed { name: "Bean Trellis".into(), crop: "Beans".into(), moisture: 40.0, temp_c: 31.0, harvest_kg: 5.1, days_to_harvest: 21, pests: 4.0 },
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s.beds.iter().map(|a| {
        let alerts: Vec<String> = a.alerts.iter().map(|x| format!("\"{}\"", x)).collect();
        format!(
            "{{\"bed\":\"{}\",\"crop\":\"{}\",\"moisture\":{},\"temp_c\":{},\"harvest_kg\":{},\"days_to_harvest\":{},\"pests\":{},\"health\":{},\"status\":\"{}\",\"alerts\":[{}]}}",
            crate::json::escape(&a.name), crate::json::escape(&a.crop),
            a.moisture, a.temp_c, a.harvest_kg, a.days_to_harvest, a.pests,
            a.health, a.status, alerts.join(",")
        )
    }).collect();
    format!(
        "{{\"agent\":\"ara1095\",\"date\":\"2026-12-17\",\"count\":{},\"mean_health\":{},\"total_harvest_kg\":{},\"alert_count\":{},\"harvest_soon\":{},\"neediest\":\"{}\",\"beds\":[{}]}}",
        s.count, s.mean_health, s.total_harvest_kg, s.alert_count, s.harvest_soon,
        crate::json::escape(&s.neediest), items.join(",")
    )
}
