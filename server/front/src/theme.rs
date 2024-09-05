#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    Light,
    Dark,
}

impl Theme {
    pub const ALL: [Theme; 2] = [Theme::Light, Theme::Dark];

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "light" => Some(Theme::Light),
            "dark" => Some(Theme::Dark),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Theme::Light => "Light",
            Theme::Dark => "Dark",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_parses_from_its_own_name() {
        for theme in Theme::ALL {
            assert_eq!(Theme::parse(theme.name()), Some(theme));
        }
    }

    #[test]
    fn parsing_ignores_case_and_surrounding_space() {
        assert_eq!(Theme::parse(" Dark "), Some(Theme::Dark));
        assert_eq!(Theme::parse("HIGH-CONTRAST"), None);
    }

    #[test]
    fn the_removed_themes_are_not_themes() {
        assert_eq!(Theme::parse("classic"), None);
        assert_eq!(Theme::parse("contrast"), None);
        assert_eq!(Theme::ALL.len(), 2);
    }

    #[test]
    fn an_unknown_name_is_not_a_theme() {
        assert_eq!(Theme::parse("neon"), None);
        assert_eq!(Theme::parse(""), None);
    }

    #[test]
    fn the_default_theme_is_the_light_one() {
        assert_eq!(Theme::default(), Theme::Light);
    }

    #[test]
    fn every_theme_has_a_label_a_reader_can_choose_by() {
        for theme in Theme::ALL {
            assert!(!theme.label().is_empty());
        }
    }
}
