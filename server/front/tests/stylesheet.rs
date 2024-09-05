use std::collections::BTreeMap;

const CSS: &str = include_str!("../static/style.css");

fn block(selector: &str) -> String {
    let start = CSS
        .find(&format!("{selector} {{"))
        .unwrap_or_else(|| panic!("no block for {selector}"));
    let open = start + selector.len() + 2;
    let end = CSS[open..].find('}').unwrap() + open;
    CSS[open..end].to_owned()
}

fn variables(selector: &str) -> BTreeMap<String, String> {
    block(selector)
        .lines()
        .filter_map(|line| line.trim().strip_prefix("--"))
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| {
            (
                name.trim().to_owned(),
                value.trim_end_matches(';').trim().to_owned(),
            )
        })
        .collect()
}

fn channel(hex: &str, at: usize) -> f64 {
    let value = f64::from(u8::from_str_radix(&hex[at..at + 2], 16).unwrap()) / 255.0;
    if value <= 0.03928 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(hex: &str) -> f64 {
    let hex = hex.trim_start_matches('#');
    0.2126 * channel(hex, 0) + 0.7152 * channel(hex, 2) + 0.0722 * channel(hex, 4)
}

fn ratio(a: &str, b: &str) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    let (light, dark) = if a > b { (a, b) } else { (b, a) };
    (light + 0.05) / (dark + 0.05)
}

#[test]
fn the_stylesheet_asks_for_nothing_outside_itself() {
    for banned in [
        "@import",
        "url(",
        "@font-face",
        "-webkit-",
        "-moz-",
        "-ms-",
        "/*",
        "<",
    ] {
        assert!(!CSS.contains(banned), "the stylesheet contains {banned}");
    }
}

#[test]
fn the_stylesheet_has_at_most_two_media_rules() {
    assert!(CSS.matches("@media").count() <= 2);
}

#[test]
fn both_themes_define_the_same_variables() {
    let light: Vec<String> = variables(":root")
        .into_iter()
        .filter(|(_, value)| value.starts_with('#'))
        .map(|(name, _)| name)
        .collect();
    let dark: Vec<String> = variables("body.theme-dark").into_keys().collect();
    assert!(light.len() >= 8, "too few colour tokens: {light:?}");
    assert_eq!(light, dark);
}

#[test]
fn every_variable_used_is_defined() {
    let defined = variables(":root");
    for part in CSS.split("var(--").skip(1) {
        let name = part.split([')', ',']).next().unwrap();
        assert!(
            defined.contains_key(name),
            "--{name} is used and not defined"
        );
    }
}

#[test]
fn colours_are_written_only_in_the_two_theme_blocks() {
    let themes = [block(":root"), block("body.theme-dark")];
    let mut rest = CSS.to_owned();
    for text in &themes {
        rest = rest.replace(text.as_str(), "");
    }
    assert!(
        !rest.contains('#'),
        "a colour is written outside the themes"
    );
    for word in [
        "rgb(", "hsl(", ": red", ": white", ": black", " red;", " white;", " black;",
    ] {
        assert!(!rest.contains(word), "{word} is written outside the themes");
    }
}

#[test]
fn text_reads_at_four_and_a_half_to_one_in_both_themes() {
    for selector in [":root", "body.theme-dark"] {
        let set = variables(selector);
        for (ink, ground) in [
            ("text", "page"),
            ("muted", "page"),
            ("link", "page"),
            ("alert", "page"),
            ("text", "band"),
            ("muted", "band"),
            ("link", "band"),
            ("text", "accent"),
            ("link", "accent"),
        ] {
            let found = ratio(&set[ink], &set[ground]);
            assert!(found >= 4.5, "{selector}: {ink} on {ground} is {found:.2}");
        }
    }
}

#[test]
fn the_type_and_space_scales_are_variables() {
    let set = variables(":root");
    for name in ["font", "small", "base", "large", "gap", "radius", "measure"] {
        assert!(set.contains_key(name), "no --{name} token");
    }
    for line in CSS
        .lines()
        .filter(|line| line.trim_start().starts_with("font-size:"))
    {
        assert!(line.contains("var(--"), "a size is not a token: {line}");
    }
}
