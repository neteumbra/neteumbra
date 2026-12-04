//! Hero: the first screen. Deliberately quiet — a large name, the role in
//! outline, one tagline and one status line. No terminal, no chips, no ghost
//! layers: everything that is not identity lives in the sections below.

use crate::config::Config;
use crate::github::Cache;
use crate::svg::*;

const W: f64 = 900.0;
const H: f64 = 300.0;

pub fn render(cfg: &Config, _cache: &Cache) -> String {
    let name = cfg.name.to_uppercase();
    let role = cfg.role.join(" ").to_uppercase();
    let status = cfg.status.to_uppercase();

    let mut body = String::new();
    body.push_str(&format!(
        r#"<rect width="{W}" height="{H}" fill="{BG}"/><rect width="{W}" height="{H}" fill="url(#glow)"/>"#
    ));
    body.push_str(&corner_brackets(W, H, 16.0, 22.0));

    // Top rail: one label, one side. The right side stays empty on purpose.
    body.push_str(&format!(
        r#"<text x="48" y="38" font-size="10" fill="{ACCENT}" letter-spacing="2.8">{}</text>"#,
        esc(&cfg.kicker.to_uppercase())
    ));

    // Name.
    body.push_str(&format!(
        r#"<text class="rise" x="48" y="136" font-size="76" font-weight="800" fill="{INK}" letter-spacing="3">{}</text>"#,
        esc(&name)
    ));

    // Role, outlined.
    body.push_str(&format!(
        r#"<text class="rise" style="animation-delay:.14s" x="48" y="192" font-size="48" font-weight="800" fill="none" stroke="{ACCENT}" stroke-width="1.5" letter-spacing="3">{}</text>"#,
        esc(&role)
    ));

    // Short accent rule.
    body.push_str(&format!(
        r#"<rect class="fade" style="animation-delay:.3s" x="48" y="210" width="88" height="2" fill="{ACCENT}"/>"#
    ));

    // Tagline.
    body.push_str(&format!(
        r#"<text class="rise" style="animation-delay:.36s" x="48" y="240" font-size="14.5" fill="{MUTED}" letter-spacing=".3">{}</text>"#,
        esc(&cfg.tagline)
    ));

    // Status + portfolio. No configured status means no status line at all —
    // not even the pulsing dot that would be left dangling with empty text.
    let portfolio = portfolio_label(cfg);
    let portfolio_text = if portfolio.is_empty() {
        String::new()
    } else {
        format!(
            r#"<text x="852" y="262" font-size="9.5" fill="{MUTED_2}" letter-spacing="1.6" text-anchor="end">{}</text>"#,
            esc(&portfolio)
        )
    };
    let status_text = if status.is_empty() {
        String::new()
    } else {
        format!(
            r#"<circle class="pulse" cx="52" cy="258" r="4" fill="{ACCENT}"/><text x="66" y="262" font-size="10.5" fill="{ACCENT}" letter-spacing="1.8">{}</text>"#,
            esc(&status)
        )
    };
    body.push_str(&status_text);
    body.push_str(&portfolio_text);

    let alt = alt(cfg);
    doc(W, H, &alt, &body, "", &defs(), Some(16.0))
}

pub fn alt(cfg: &Config) -> String {
    let tagline = cfg.tagline.trim().trim_end_matches('.').trim();
    let mut out = format!(
        "{} — {} {}. {}.",
        cfg.name,
        title_case(cfg.role.first().map(String::as_str).unwrap_or("")),
        title_case(cfg.role.get(1).map(String::as_str).unwrap_or("")),
        tagline
    );
    if !cfg.status.trim().is_empty() {
        out.push_str(&format!(" {}.", sentence_case(&cfg.status)));
    }
    out
}

/// The hero's bottom rail points at the portfolio URL from the config, not at
/// the GitHub handle: the profile lives on GitHub Pages.
fn portfolio_label(cfg: &Config) -> String {
    cfg.contacts
        .iter()
        .find(|c| c.label.eq_ignore_ascii_case("portfolio"))
        .map(|c| {
            c.url
                .trim_start_matches("https://")
                .trim_start_matches("http://")
                .trim_end_matches('/')
                .to_uppercase()
        })
        .unwrap_or_default()
}

fn defs() -> String {
    format!(
        r#"<radialGradient id="glow" cx="78%" cy="-12%" r="88%"><stop offset="0" stop-color="{ACCENT}" stop-opacity=".15"/><stop offset=".55" stop-color="{ACCENT}" stop-opacity=".04"/><stop offset="1" stop-color="{ACCENT}" stop-opacity="0"/></radialGradient>"#
    )
}

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let lower = word.to_lowercase();
            let mut chars = lower.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn sentence_case(s: &str) -> String {
    title_case(&s.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn config() -> Config {
        serde_json::from_str(include_str!("../../profile.config.json")).unwrap()
    }

    #[test]
    fn hero_stays_inside_its_frame() {
        let svg = render(&config(), &Cache::default());
        assert!(svg.contains("viewBox=\"0 0 900 300\""));
        assert!(svg.contains("aria-label="));
        assert!(svg.contains(">NETEUMBRA</text>"));
        assert!(!svg.contains("<script"));
    }

    #[test]
    fn hero_is_just_identity() {
        let svg = render(&config(), &Cache::default());
        for needle in [
            "whoami",
            "cat stack.txt",
            "systemctl",
            "UTC-3",
            "PORTFOLIO 2026",
            "SECURITY BY DEFAULT",
        ] {
            assert!(!svg.contains(needle), "{needle} should not be in the hero");
        }
        assert!(svg.contains("FULLSTACK SECURITY DEV"));
        assert!(svg.contains("NETEUMBRA.GITHUB.IO"));
        assert!(!svg.contains("GITHUB.COM/"));
        assert!(!svg.contains("AVAILABLE FOR NEW PROJECTS"));
        assert!(!svg.contains("class=\"pulse\""));
        assert!(svg.contains("prefers-reduced-motion"));
    }

    #[test]
    fn hero_keeps_an_explicit_status() {
        let cfg: Config = serde_json::from_str(
            r#"{
              "handle":"x","brand":"X","name":"X","role":["A","B"],"tagline":"t",
              "status":"OPEN","about":"a","contacts":[]
            }"#,
        )
        .unwrap();
        let svg = render(&cfg, &Cache::default());
        assert!(svg.contains(">OPEN</text>"));
        assert!(svg.contains("class=\"pulse\""));
        assert_eq!(alt(&cfg), "X — A B. t. Open.");
    }
}
