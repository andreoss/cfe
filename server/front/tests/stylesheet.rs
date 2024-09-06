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
            ("page", "link"),
            ("alert", "band"),
            ("alert", "accent"),
            ("muted", "accent"),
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

fn emitted_classes() -> std::collections::BTreeSet<String> {
    let dir = format!("{}/src/html", env!("CARGO_MANIFEST_DIR"));
    let mut found = std::collections::BTreeSet::new();
    let mut paths = vec![std::path::PathBuf::from(format!(
        "{}/src/markup.rs",
        env!("CARGO_MANIFEST_DIR")
    ))];
    for entry in std::fs::read_dir(dir).unwrap() {
        paths.push(entry.unwrap().path());
    }
    for path in paths {
        if path.file_name().unwrap() == "tests.rs" || path.extension().unwrap() != "rs" {
            continue;
        }
        let source = std::fs::read_to_string(path).unwrap();
        for part in source.split("class=\\\"").skip(1) {
            let value = part.split("\\\"").next().unwrap();
            for name in value.split_whitespace() {
                if !name.contains('{') && !name.contains('}') {
                    found.insert(name.to_owned());
                }
            }
        }
    }
    found
}

#[test]
fn every_class_a_page_emits_is_styled_or_a_named_hook() {
    const HOOKS: [&str; 4] = ["theme-light", "hit-topic", "hit-comment", "actor"];
    let styled = styled_classes();
    let unstyled: Vec<String> = emitted_classes()
        .into_iter()
        .filter(|name| !HOOKS.contains(&name.as_str()))
        .filter(|name| !styled.contains(name))
        .collect();
    assert!(unstyled.is_empty(), "classes with no style: {unstyled:?}");
}

#[test]
fn controls_keep_the_base_size_on_a_narrow_screen() {
    let narrow = &CSS[CSS.find("@media").unwrap()..];
    let rule = narrow
        .split('}')
        .find(|rule| rule.contains("select"))
        .expect("no rule for controls on a narrow screen");
    assert!(rule.contains("input"));
    assert!(rule.contains("textarea"));
    assert!(rule.contains("font-size: var(--base)"));
}

fn styled_classes() -> std::collections::BTreeSet<String> {
    let mut found = std::collections::BTreeSet::new();
    for part in CSS.split('.').skip(1) {
        let name: String = part
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if !name.is_empty() && !name.chars().next().unwrap().is_ascii_digit() {
            found.insert(name);
        }
    }
    found
}

#[test]
fn a_class_counts_as_styled_only_by_its_whole_name() {
    let styled = styled_classes();
    assert!(styled.contains("tags"));
    assert!(styled.contains("tag"));
    assert!(!styled.contains("tag-"));
    assert!(!styled.contains("5rem"));
}

#[test]
fn a_control_border_reads_at_three_to_one_in_both_themes() {
    for selector in [":root", "body.theme-dark"] {
        let set = variables(selector);
        let found = ratio(&set["edge"], &set["page"]);
        assert!(found >= 3.0, "{selector}: edge on page is {found:.2}");
    }
    let control = CSS
        .split('}')
        .find(|rule| rule.contains("input,") && rule.contains("border: 1px solid"))
        .expect("no rule for controls");
    assert!(control.contains("var(--edge)"));
}

#[test]
fn a_disabled_control_does_not_look_pressable() {
    let rule = CSS
        .split('}')
        .find(|rule| rule.contains("button:disabled"))
        .expect("no rule for a disabled control");
    assert!(rule.contains("cursor: default"));
    assert!(rule.contains("var(--muted)"));
}

#[test]
fn native_controls_follow_the_theme() {
    assert!(block(":root").contains("color-scheme: light"));
    assert!(block("body.theme-dark").contains("color-scheme: dark"));
}

#[test]
fn the_skip_link_takes_no_room_until_it_is_focused() {
    let rule = CSS
        .split('}')
        .find(|rule| rule.contains(".skip {"))
        .expect("no rule for the skip block");
    assert!(rule.contains("padding: 0"));
}

#[test]
fn list_rows_give_way_on_a_narrow_screen() {
    let narrow = &CSS[CSS.find("@media").unwrap()..];
    assert!(narrow.contains(".topics th[scope=\"row\"]"));
    assert!(narrow.contains("width: auto"));
}

#[test]
fn list_tables_stack_on_a_narrow_screen_and_keep_their_headings() {
    let narrow = &CSS[CSS.find("@media").unwrap()..];
    let stack = narrow
        .split('}')
        .find(|rule| rule.contains(".topics tr"))
        .expect("no stacking rule");
    assert!(stack.contains("display: block"));
    let head = narrow
        .split('}')
        .find(|rule| rule.contains(".topics thead"))
        .expect("no rule for the headings");
    assert!(head.contains("left: -9999px"));
    assert!(!head.contains("display: none"));
}
