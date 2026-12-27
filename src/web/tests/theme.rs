//! Cascade's palette: every color variable, both themes, on upstream's 2.0
//! layout (templates/_cascade_theme.html).

use super::*;

/// The Cascade palette as the calendar has shown it since the rebrand.
const LIGHT: &[(&str, &str)] = &[
    ("--ocean", "#1A3A4A"),
    ("--ocean-mid", "#2A5A6A"),
    ("--ocean-deep", "#0E2530"),
    ("--ocean-light", "#E8F0F3"),
    ("--ocean-line", "#C4D8E0"),
    ("--coral", "#E07A5F"),
    ("--coral-hover", "#D06A50"),
    ("--coral-deep", "#C4563F"),
    ("--coral-text", "#A84526"),
    ("--coral-soft", "rgba(224, 122, 95, 0.09)"),
    ("--coral-line", "rgba(224, 122, 95, 0.30)"),
    ("--bg", "#F5F3F0"),
    ("--bg-warm", "#FAF9F7"),
    ("--surface", "#FFFFFF"),
    ("--surface-hover", "#FAFAF9"),
    ("--surface-sunken", "#F1EFEC"),
    ("--border", "#E8E6E3"),
    ("--border-hover", "#D5D3D0"),
    ("--border-strong", "#C6C3BE"),
    ("--field-border", "#918D87"),
    ("--field-bg", "#FAF9F7"),
    ("--text", "#22201D"),
    ("--heading", "var(--ocean)"),
    ("--text-secondary", "#5F5D5A"),
    ("--text-muted", "#757370"),
    ("--text-inverse", "#FFFFFF"),
    ("--accent", "#1A3A4A"),
    ("--accent-hover", "#2A5A6A"),
    ("--accent-subtle", "#E8F0F3"),
    ("--accent-border", "#BFD5DE"),
    ("--accent-muted", "#8CA0A8"),
    ("--btn-primary-bg", "var(--accent)"),
    ("--btn-primary-bg-hover", "var(--accent-hover)"),
    ("--btn-primary-fg", "#FFFFFF"),
    ("--focus-ring", "var(--coral)"),
    ("--success", "#2D6A4F"),
    ("--success-bg", "#E7F2EB"),
    ("--success-border", "#BEDCCA"),
    ("--warning", "#7A5C18"),
    ("--warning-bg", "#FBF3DF"),
    ("--warning-border", "#E7D6A6"),
    ("--error-text", "#B03A2B"),
    ("--error-bg", "#FBEBE8"),
    ("--error-border", "#EEC5BD"),
    ("--info", "#2A5A6A"),
    ("--info-bg", "#E8F0F3"),
    ("--info-border", "#BFD5DE"),
    ("--font-body", "'Plus Jakarta Sans', ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, \"Segoe UI\", Roboto, sans-serif"),
    ("--font-display", "'Bricolage Grotesque', 'Plus Jakarta Sans', ui-sans-serif, system-ui, sans-serif"),
    ("--font-mono", "'DM Mono', ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"),
    ("--radius-sm", "6px"),
    ("--radius", "9px"),
    ("--radius-lg", "14px"),
    ("--shadow", "0 1px 2px rgba(34, 32, 29, 0.05), 0 1px 3px rgba(34, 32, 29, 0.04)"),
    ("--shadow-lg", "0 8px 24px rgba(34, 32, 29, 0.10), 0 2px 6px rgba(34, 32, 29, 0.05)"),
    ("--shadow-primary", "0 8px 20px rgba(26, 58, 74, 0.20)"),
    ("--ease", "cubic-bezier(0.16, 1, 0.3, 1)"),
];

const DARK: &[(&str, &str)] = &[
    ("--ocean-light", "rgba(111, 187, 209, 0.14)"),
    ("--ocean-line", "rgba(111, 187, 209, 0.28)"),
    ("--coral", "#E88C73"),
    ("--coral-hover", "#F0A48F"),
    ("--coral-deep", "#D06A50"),
    ("--coral-text", "#F0A48F"),
    ("--coral-soft", "rgba(232, 140, 115, 0.12)"),
    ("--coral-line", "rgba(232, 140, 115, 0.32)"),
    ("--bg", "#0F1A20"),
    ("--bg-warm", "#16232B"),
    ("--surface", "#1C2A34"),
    ("--surface-hover", "#24333E"),
    ("--surface-sunken", "#14212A"),
    ("--border", "rgba(255, 255, 255, 0.10)"),
    ("--border-hover", "rgba(255, 255, 255, 0.20)"),
    ("--border-strong", "rgba(255, 255, 255, 0.30)"),
    ("--field-border", "rgba(255, 255, 255, 0.34)"),
    ("--field-bg", "#16242D"),
    ("--text", "#E8ECF0"),
    ("--heading", "#F2F6F8"),
    ("--text-secondary", "#9FB2BE"),
    ("--text-muted", "#8698A5"),
    ("--text-inverse", "#0F1A20"),
    ("--accent", "#6FBBD1"),
    ("--accent-hover", "#8CCDE0"),
    ("--accent-subtle", "rgba(111, 187, 209, 0.13)"),
    ("--accent-border", "rgba(111, 187, 209, 0.32)"),
    ("--accent-muted", "rgba(111, 187, 209, 0.45)"),
    ("--btn-primary-bg", "#2E6577"),
    ("--btn-primary-bg-hover", "#38788D"),
    ("--btn-primary-fg", "#FFFFFF"),
    ("--success", "#63D6A2"),
    ("--success-bg", "rgba(52, 211, 153, 0.13)"),
    ("--success-border", "rgba(52, 211, 153, 0.28)"),
    ("--warning", "#E7B65F"),
    ("--warning-bg", "rgba(245, 158, 11, 0.13)"),
    ("--warning-border", "rgba(245, 158, 11, 0.28)"),
    ("--error-text", "#F2907E"),
    ("--error-bg", "rgba(224, 90, 70, 0.14)"),
    ("--error-border", "rgba(224, 90, 70, 0.30)"),
    ("--info", "#6FBBD1"),
    ("--info-bg", "rgba(111, 187, 209, 0.12)"),
    ("--info-border", "rgba(111, 187, 209, 0.28)"),
    (
        "--shadow",
        "0 1px 2px rgba(0, 0, 0, 0.35), 0 1px 3px rgba(0, 0, 0, 0.25)",
    ),
    (
        "--shadow-lg",
        "0 10px 30px rgba(0, 0, 0, 0.45), 0 2px 6px rgba(0, 0, 0, 0.30)",
    ),
    ("--shadow-primary", "0 8px 20px rgba(0, 0, 0, 0.40)"),
];

/// The colors of upstream's own palette (its base.html, both themes).
const UPSTREAM_COLORS: &[&str] = &[
    "#f4f2ee",
    "#fcfbf8",
    "#f5f2ec",
    "#1c1917",
    "#57514a",
    "#736b63",
    "#e7e2da",
    "#a8a29e",
    "#2563eb",
    "#1d4ed8",
    "#eff6ff",
    "#bfdbfe",
    "#93c5fd",
    "#16a34a",
    "#fef2f2",
    "#dc2626",
    "#b45309",
    "#0f0e0c",
    "#1b1917",
    "#26231f",
    "#faf8f5",
    "#b0a89f",
    "#9d958c",
    "#2e2a26",
    "#3b82f6",
    "#60a5fa",
    "#1e40af",
    "#22c55e",
    "#f87171",
    "#fbbf24",
    "59,130,246",
];

/// The custom properties set in the block of `selector`.
fn variables(css: &str, selector: &str) -> Vec<(String, String)> {
    let start = css.find(&format!("\n  {selector} {{")).expect(selector);
    let block = &css[start..];
    let block = &block[block.find('{').unwrap() + 1..block.find("\n  }").unwrap()];
    let mut clean = String::new();
    let mut rest = block;
    while let Some((before, comment)) = rest.split_once("/*") {
        clean.push_str(before);
        rest = comment.split_once("*/").expect("closed comment").1;
    }
    clean.push_str(rest);
    clean
        .split(';')
        .filter_map(|line| line.trim().split_once(':'))
        .filter(|(name, _)| name.starts_with("--"))
        .map(|(name, value)| {
            let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
            (name.to_string(), value)
        })
        .collect()
}

#[test]
fn both_themes_keep_every_cascade_color() {
    let css = include_str!("../../../templates/_cascade_theme.html");
    for (selector, expected) in [(":root", LIGHT), ("html.dark", DARK)] {
        let expected: Vec<(String, String)> = expected
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        assert_eq!(variables(css, selector), expected, "{selector}");
    }
}

/// The variables upstream's stylesheets read all have a Cascade value, so a
/// surface added upstream cannot fall back to nothing.
#[test]
fn every_variable_the_templates_use_is_defined() {
    let mut defined = std::collections::HashSet::new();
    let mut used = std::collections::BTreeSet::new();
    each_template(|path, source| {
        for (at, _) in source.match_indices("--") {
            let name: String = source[at..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
                .collect();
            let after = source[at + name.len()..].trim_start();
            if source[..at].ends_with("var(") {
                // A fallback in the call covers an undefined name.
                if !after.starts_with(',') {
                    used.insert((name, path.display().to_string()));
                }
            } else if after.starts_with(':') {
                defined.insert(name);
            }
        }
    });
    let missing: Vec<_> = used.iter().filter(|(n, _)| !defined.contains(n)).collect();
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn no_page_carries_an_upstream_color() {
    let mut found = Vec::new();
    each_template(|path, source| {
        let source = source.to_ascii_lowercase().replace(", ", ",");
        for color in UPSTREAM_COLORS {
            if source.contains(color) {
                found.push(format!("{}: {color}", path.display()));
            }
        }
    });
    assert!(found.is_empty(), "{found:#?}");
}

/// The palette reaches a page through base.html, after upstream's rules and
/// before the admin's accent.
#[tokio::test]
async fn pages_load_the_palette_before_the_accent() {
    let (app, _, session, _) = setup_test_app().await;
    for uri in ["/auth/login", "/u/testuser", "/dashboard"] {
        let response = app
            .clone()
            .oneshot(get_authed(uri, &session))
            .await
            .unwrap();
        let html = body_string(response).await;
        if html.is_empty() {
            continue; // a signed-in visitor is redirected from the login page
        }
        let palette = html
            .find("--ocean: #1A3A4A;")
            .unwrap_or_else(|| panic!("{uri}"));
        let accent = html.find("/accent.css").unwrap_or_else(|| panic!("{uri}"));
        assert!(palette < accent, "{uri}");
    }
}

fn each_template(mut check: impl FnMut(&std::path::Path, &str)) {
    let mut dirs = vec![std::path::PathBuf::from("templates")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|ext| ext == "html") {
                check(&path, &std::fs::read_to_string(&path).unwrap());
            }
        }
    }
}
