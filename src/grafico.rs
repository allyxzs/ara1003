use crate::nucleo::{assess, Reach};

/// Overall-risk bars per reach, deterministic byte-for-byte.
pub fn chart_svg(reaches: &[Reach]) -> String {
    let s = assess(reaches).expect("demo reaches are valid");
    let colors = |lvl: &str| match lvl {
        "critical" => "#ef4444",
        "high" => "#f97316",
        "moderate" => "#facc15",
        _ => "#22c55e",
    };
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"River risk by reach\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#180f04\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#fff7ed\">ARA 1003 — Overall river risk by reach (0-10)</text>\n");
    for (i, a) in s.ranking.iter().enumerate() {
        let y = 86 + i * 64;
        let w = a.overall / 10.0 * 520.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#fed7aa\">{}</text>",
            y + 22, a.name
        ));
        out.push_str(&format!(
            "<rect x=\"240\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"{}\"/>",
            y, w, colors(a.level)
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.2} {}</text>\n",
            252.0 + w, y + 22, a.overall, a.level
        ));
    }
    out.push_str("</svg>\n");
    out
}
