use super::*;

pub(super) fn moderation_notes(chrome: &Chrome, name: &str, view: &ProfileView) -> String {
    format!(
        "{}{}{}",
        ignore_note(view.ignored),
        ban_note(view.ban.as_ref()),
        moderation_forms(chrome, name, view),
    )
}

fn moderation_forms(chrome: &Chrome, name: &str, view: &ProfileView) -> String {
    let mut out = ignore_form(chrome, name, view.ignored);
    if !view.moderator {
        return out;
    }
    out.push_str(&ban_form(chrome, name, view.ban.as_ref()));
    out.push_str(&reason_form(
        chrome,
        &warn_address(name),
        "Warn",
        "Warn this account",
    ));
    out.push_str(&token_form(
        chrome,
        &promote_address(name),
        "Promote to moderator",
    ));
    out.push_str(&role_form(chrome, name));
    out.push_str(&remark_form(chrome, name, view.remark.as_deref()));
    out
}

fn ignore_form(chrome: &Chrome, name: &str, ignored: Option<bool>) -> String {
    match ignored {
        Some(true) => token_form(chrome, &stop_ignoring_address(name), "Stop ignoring"),
        Some(false) => token_form(chrome, &ignore_address(name), "Ignore this account"),
        None => String::new(),
    }
}

fn ban_form(chrome: &Chrome, name: &str, ban: Option<&BanState>) -> String {
    if ban.map(|ban| ban.banned) == Some(true) {
        return token_form(chrome, &lift_ban_address(name), "Lift the ban");
    }
    format!(
        concat!(
            "<form class=\"moderation\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><label for=\"ban-reason\">Reason</label>\n",
            "<input id=\"ban-reason\" name=\"reason\" type=\"text\" required></p>\n",
            "<p><label for=\"ban-days\">Days</label>\n",
            "<input id=\"ban-days\" name=\"days\" type=\"number\" min=\"1\"></p>\n",
            "<p><button type=\"submit\">Ban this account</button></p>\n",
            "</form>\n",
        ),
        action = escape(&ban_address(name)),
        token = escape(&chrome.token),
    )
}

fn reason_form(chrome: &Chrome, action: &str, label: &str, legend: &str) -> String {
    format!(
        concat!(
            "<form class=\"moderation\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><label for=\"{id}\">{legend}</label>\n",
            "<input id=\"{id}\" name=\"reason\" type=\"text\" required></p>\n",
            "<p><button type=\"submit\">{label}</button></p>\n",
            "</form>\n",
        ),
        action = escape(action),
        token = escape(&chrome.token),
        id = escape(&label.to_lowercase().replace(' ', "-")),
        legend = escape(legend),
        label = escape(label),
    )
}

fn token_form(chrome: &Chrome, action: &str, label: &str) -> String {
    format!(
        concat!(
            "<form class=\"moderation\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><button type=\"submit\">{label}</button></p>\n",
            "</form>\n",
        ),
        action = escape(action),
        token = escape(&chrome.token),
        label = escape(label),
    )
}

fn role_form(chrome: &Chrome, name: &str) -> String {
    format!(
        concat!(
            "<form class=\"moderation\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><label for=\"role\">Standing</label>\n",
            "<select id=\"role\" name=\"role\">\n",
            "<option value=\"user\">user</option>\n",
            "<option value=\"corrector\">corrector</option>\n",
            "<option value=\"moderator\">moderator</option>\n",
            "</select></p>\n",
            "<p><button type=\"submit\">Set the standing</button></p>\n",
            "</form>\n",
        ),
        action = escape(&role_address(name)),
        token = escape(&chrome.token),
    )
}

fn remark_form(chrome: &Chrome, name: &str, remark: Option<&str>) -> String {
    let mut out = format!(
        concat!(
            "<form class=\"moderation\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><label for=\"remark-text\">A remark about this account</label>\n",
            "<textarea id=\"remark-text\" name=\"text\" rows=\"3\">{remark}</textarea></p>\n",
            "<p><button type=\"submit\">Keep the remark</button></p>\n",
            "</form>\n",
        ),
        action = escape(&remark_address(name)),
        token = escape(&chrome.token),
        remark = escape(remark.unwrap_or_default()),
    );
    if remark.is_some() {
        out.push_str(&token_form(
            chrome,
            &account_remark_removal_address(name),
            "Take the remark away",
        ));
    }
    out
}

fn ban_address(name: &str) -> String {
    about(name, "/ban")
}

fn lift_ban_address(name: &str) -> String {
    about(name, "/ban/lift")
}

fn warn_address(name: &str) -> String {
    about(name, "/warn")
}

fn promote_address(name: &str) -> String {
    about(name, "/promote")
}

fn role_address(name: &str) -> String {
    about(name, "/role")
}

fn ignore_address(name: &str) -> String {
    about(name, "/ignore")
}

fn stop_ignoring_address(name: &str) -> String {
    about(name, "/ignore/stop")
}

fn remark_address(name: &str) -> String {
    about(name, "/remark")
}

fn account_remark_removal_address(name: &str) -> String {
    about(name, "/remark/remove")
}

fn ignore_note(ignored: Option<bool>) -> String {
    let words = match ignored {
        Some(true) => "You ignore this account.",
        Some(false) => "You do not ignore this account.",
        None => return String::new(),
    };
    format!("<p class=\"ignore\">{words}</p>\n")
}

fn ban_note(ban: Option<&BanState>) -> String {
    let Some(ban) = ban else {
        return String::new();
    };
    if !ban.banned {
        return "<p class=\"ban\">This account is not banned.</p>\n".to_owned();
    }
    let mut words = "This account is banned".to_owned();
    if let Some(reason) = ban.reason.as_deref() {
        words.push_str(&format!(" for {}", escape(reason)));
    }
    if let Some(until) = ban.until.as_deref() {
        words.push_str(&format!(" until {}", escape(until)));
    }
    format!("<p class=\"ban\">{words}.</p>\n")
}

pub fn reports_page(chrome: &Chrome, reports: &[ReportView], page: &PageInfo) -> String {
    let mut out = "<h2>Open reports</h2>\n".to_owned();
    if reports.is_empty() {
        out.push_str("<p class=\"empty\">No open reports.</p>\n");
        return out;
    }
    out.push_str("<ol class=\"reports\">\n");
    for report in reports {
        out.push_str(&format!(
            concat!(
                "<li class=\"report\">\n",
                "<p class=\"target\"><a href=\"{target}\">{what}</a></p>\n",
                "<p class=\"reason\">{reason}</p>\n",
                "<p class=\"when\">{kind} &#183; by <span class=\"writer\">{reporter}</span> ",
                "at <time datetime=\"{stamp}\">{shown}</time></p>\n",
                "<form class=\"inline\" method=\"post\" action=\"{close}\">\n",
                "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
                "<button type=\"submit\">Close</button>\n",
                "</form>\n",
                "</li>\n",
            ),
            target = escape(&report_target(report)),
            what = match report.comment_id {
                Some(_) => "A remark",
                None => "A subject",
            },
            reason = escape(&report.reason),
            kind = escape(&report.kind),
            reporter = escape(&report.reporter),
            stamp = escape(&report.created_at),
            shown = escape(&shown_date(&report.created_at)),
            close = escape(&report_close_address(&report.id)),
            token = escape(&chrome.token),
        ));
    }
    out.push_str("</ol>\n");
    out.push_str(&pager(REPORTS_ADDRESS, page));
    out
}

fn report_target(report: &ReportView) -> String {
    let subject = subject_address(&report.topic_id);
    match report.comment_id.as_deref() {
        Some(remark) => format!("{subject}#remark-{remark}"),
        None => subject,
    }
}

fn report_kinds() -> String {
    let kinds = [
        ("rule", "against the rules"),
        ("spelling", "spelling"),
        ("tag", "wrong tags"),
        ("group", "wrong group"),
    ];
    kinds
        .iter()
        .map(|(kind, words)| format!("<option value=\"{kind}\">{words}</option>\n"))
        .collect()
}

pub(super) fn report_form(id: &str, token: &str, action: &str, legend: &str) -> String {
    format!(
        concat!(
            "<form class=\"report\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<label for=\"{id}-kind\">{legend}</label>\n",
            "<select id=\"{id}-kind\" name=\"kind\">{kinds}</select>\n",
            "<label for=\"{id}-reason\">Why</label>\n",
            "<input id=\"{id}-reason\" name=\"reason\" type=\"text\" required>\n",
            "<button type=\"submit\">Report</button>\n",
            "</form>\n",
        ),
        action = escape(action),
        token = escape(token),
        id = escape(id),
        legend = escape(legend),
        kinds = report_kinds(),
    )
}

pub(super) fn report_address(topic: &str) -> String {
    under(topic, "/report")
}

pub(super) fn remark_report_address(topic: &str, remark: &str) -> String {
    under_remark(topic, remark, "/report")
}

fn report_close_address(id: &str) -> String {
    format!("/reports/{}/close", client::encode_path(id))
}

pub fn warnings_page(chrome: &Chrome, warnings: &[WarningView]) -> String {
    let open = warnings.iter().any(|warning| !warning.acknowledged);
    let mut out = "<h2>Warnings</h2>\n".to_owned();
    if warnings.is_empty() {
        out.push_str("<p class=\"empty\">No warnings have been given.</p>\n");
    } else {
        out.push_str("<ol class=\"warnings\">\n");
        for warning in warnings {
            out.push_str(&format!(
                concat!(
                    "<li class=\"warning\">\n",
                    "<p class=\"reason\">{reason}</p>\n",
                    "<p class=\"when\">{when} &#183; {state}</p>\n",
                    "</li>\n"
                ),
                reason = escape(&warning.reason),
                when = escape(&warning.created_at),
                state = if warning.acknowledged {
                    "acknowledged"
                } else {
                    "open"
                },
            ));
        }
        out.push_str("</ol>\n");
    }
    if open {
        out.push_str(&format!(
            concat!(
                "<form class=\"acknowledge\" method=\"post\" action=\"/me/warnings/acknowledge\">\n",
                "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
                "<p><button type=\"submit\">Acknowledge</button></p>\n",
                "</form>\n"
            ),
            token = escape(&chrome.token),
        ));
    }
    out
}
