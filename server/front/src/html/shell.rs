use super::*;

#[derive(Clone)]
pub struct Chrome {
    pub(super) theme: Theme,
    pub(super) token: String,
    pub(super) account: Option<String>,
    pub(super) standing: Option<String>,
    pub(super) return_to: String,
}

impl Chrome {
    pub fn new(theme: Theme, token: &str) -> Self {
        Self {
            theme,
            token: token.to_owned(),
            account: None,
            standing: None,
            return_to: "/".to_owned(),
        }
    }

    pub fn account(mut self, name: &str, standing: &str) -> Self {
        self.account = Some(name.to_owned());
        self.standing = Some(standing.to_owned());
        self
    }

    pub fn standing(&self) -> Option<&str> {
        self.standing.as_deref()
    }

    pub fn return_to(mut self, address: &str) -> Self {
        self.return_to = address.to_owned();
        self
    }

    pub fn account_name(&self) -> Option<&str> {
        self.account.as_deref()
    }
}

pub fn page(chrome: &Chrome, title: &str, body: &str) -> String {
    format!(
        concat!(
            "<!DOCTYPE html>\n",
            "<html lang=\"en\" class=\"theme-{theme}\">\n",
            "<head>\n",
            "<meta charset=\"utf-8\">\n",
            "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n",
            "<title>{title} &#183; Forum</title>\n",
            "<link rel=\"stylesheet\" href=\"/static/style.css\">\n",
            "</head>\n",
            "<body class=\"theme-{theme}\">\n",
            "<p class=\"skip\"><a href=\"#main\">Skip to the content</a></p>\n",
            "<header class=\"masthead\">\n",
            "<h1><a href=\"/\">Forum</a></h1>\n",
            "{ways}",
            "<div class=\"tools\">\n",
            "{account}",
            "{picker}",
            "</div>\n",
            "</header>\n",
            "<main id=\"main\">\n",
            "{body}\n",
            "</main>\n",
            "</body>\n",
            "</html>\n"
        ),
        theme = chrome.theme.name(),
        title = escape(title),
        ways = wayfinding(chrome),
        account = account_box(chrome),
        picker = theme_picker(chrome.theme, &chrome.return_to, &chrome.token),
        body = body,
    )
}

fn wayfinding(chrome: &Chrome) -> String {
    let mut out = concat!(
        "<nav class=\"ways\" aria-label=\"Wayfinding\">\n",
        "<a href=\"/search\">Search</a>\n",
        "<a href=\"/archive\">Archive</a>\n",
        "<a href=\"/activity\">Activity</a>\n",
    )
    .to_owned();
    if chrome.account_name().is_some() {
        out.push_str(concat!(
            "<a href=\"/bookmarks\">Bookmarks</a>\n",
            "<a href=\"/watched\">Watched</a>\n",
            "<a href=\"/notifications\">Notifications</a>\n",
        ));
    }
    out.push_str("</nav>\n");
    out
}

fn account_box(chrome: &Chrome) -> String {
    match chrome.account.as_deref() {
        Some(name) => format!(
            concat!(
                "<div class=\"account\">\n",
                "<p class=\"who\">Signed in as <a href=\"{name}\">{shown}</a></p>\n",
                "<form method=\"post\" action=\"/sign-out\">\n",
                "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
                "<button type=\"submit\">Sign out</button>\n",
                "</form>\n",
                "</div>\n"
            ),
            name = escape(&about(name, "")),
            shown = escape(name),
            token = escape(&chrome.token),
        ),
        None => concat!(
            "<div class=\"account\">\n",
            "<p class=\"who\"><a href=\"/sign-in\">Sign in</a> or ",
            "<a href=\"/register\">register</a></p>\n",
            "</div>\n"
        )
        .to_owned(),
    }
}

pub(super) fn theme_picker(current: Theme, return_to: &str, token: &str) -> String {
    let mut options = String::new();
    for theme in Theme::ALL {
        options.push_str(&format!(
            "<option value=\"{name}\"{selected}>{label}</option>",
            name = theme.name(),
            label = escape(theme.label()),
            selected = if theme == current { " selected" } else { "" },
        ));
    }
    format!(
        concat!(
            "<form class=\"theme-picker\" method=\"post\" action=\"/theme\">\n",
            "<label for=\"theme\">Theme</label>\n",
            "<select id=\"theme\" name=\"theme\">{options}</select>\n",
            "<input type=\"hidden\" name=\"return_to\" value=\"{return_to}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<button type=\"submit\">Apply</button>\n",
            "</form>\n"
        ),
        options = options,
        return_to = escape(return_to),
        token = escape(token),
    )
}

pub(super) fn problem_paragraph(problem: Option<&str>) -> String {
    match problem {
        Some(words) => format!("<p class=\"problem\">{words}</p>\n", words = escape(words)),
        None => String::new(),
    }
}

pub(super) fn field(id: &str, label: &str, kind: &str, autocomplete: &str, value: &str) -> String {
    format!(
        concat!(
            "<p><label for=\"{id}\">{label}</label>\n",
            "<input id=\"{id}\" name=\"{id}\" type=\"{kind}\" autocomplete=\"{auto}\"",
            " value=\"{value}\" required></p>\n"
        ),
        id = escape(id),
        label = escape(label),
        kind = kind,
        auto = autocomplete,
        value = escape(value),
    )
}

pub(super) fn form_page(
    heading: &str,
    action: &str,
    token: &str,
    fields: &str,
    button: &str,
    problem: Option<&str>,
) -> String {
    format!(
        concat!(
            "<h2>{heading}</h2>\n",
            "{problem}",
            "<form class=\"account-form\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "{fields}",
            "<p><button type=\"submit\">{button}</button></p>\n",
            "</form>\n"
        ),
        heading = escape(heading),
        problem = problem_paragraph(problem),
        action = escape(action),
        token = escape(token),
        fields = fields,
        button = escape(button),
    )
}

pub fn message(chrome: &Chrome, heading: &str, detail: &str) -> String {
    page(
        chrome,
        heading,
        &format!(
            "<div class=\"notice\">\n<h2>{heading}</h2>\n<p>{detail}</p>\n<p><a href=\"/\">Back to the sections</a></p>\n</div>",
            heading = escape(heading),
            detail = escape(detail),
        ),
    )
}

pub fn scripting_free(html: &str) -> bool {
    let lower = html.to_ascii_lowercase();
    if lower.contains("<script") || lower.contains("<noscript") || lower.contains("<iframe") {
        return false;
    }
    let bytes: Vec<char> = lower.chars().collect();
    let mut inside_tag = false;
    let mut tag_starts_at = 0;
    for (index, character) in bytes.iter().enumerate() {
        match character {
            '<' => {
                inside_tag = true;
                tag_starts_at = index;
                continue;
            }
            '>' => {
                if inside_tag && tag(&bytes, tag_starts_at..index + 1).contains("javascript:") {
                    return false;
                }
                inside_tag = false;
                continue;
            }
            ' ' if inside_tag => {}
            _ => continue,
        }
        let rest: String = bytes[index + 1..].iter().collect();
        if !rest.starts_with("on") {
            continue;
        }
        let tail: String = rest
            .chars()
            .skip(2)
            .take_while(|c| c.is_alphanumeric())
            .collect();
        let after: String = rest
            .chars()
            .skip(2 + tail.chars().count())
            .take(2)
            .collect();
        if !tail.is_empty() && after.starts_with('=') {
            return false;
        }
    }
    !inside_tag || !tag(&bytes, tag_starts_at..bytes.len()).contains("javascript:")
}

pub(super) fn tag(bytes: &[char], span: std::ops::Range<usize>) -> String {
    bytes[span].iter().collect()
}
