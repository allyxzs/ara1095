use crate::nucleo::{monitor, Bed};

/// Bed health bars, deterministic byte-for-byte.
pub fn chart_svg(beds: &[Bed]) -> String {
    let s = monitor(beds).expect("demo beds are valid");
    let colors = |st: &str| match st {
        "thriving" => "#3ddc84",
        "stable" => "#a3e635",
        "attention" => "#facc15",
        _ => "#ef4444",
    };
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 520\" role=\"img\" aria-label=\"Urban garden bed health\">\n");
    out.push_str("<rect width=\"880\" height=\"520\" fill=\"#07140d\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#ecfdf5\">ARA 1095 — Garden-bed health (0-100)</text>\n");
    for (i, a) in s.beds.iter().enumerate() {
        let y = 86 + i * 64;
        let w = a.health / 100.0 * 460.0;
        out.push_str(&format!("<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#bbf7d0\">{}</text>", y + 22, a.name));
        out.push_str(&format!("<rect x=\"240\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"{}\"/>", y, w, colors(a.status)));
        out.push_str(&format!("<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.2} {} · {} kg</text>\n", 252.0 + w, y + 22, a.health, a.status, a.harvest_kg));
    }
    out.push_str("</svg>\n");
    out
}
