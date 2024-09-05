use super::*;

pub fn subject_form_page(section: &Section, chrome: &Chrome, problem: Option<&str>) -> String {
    format!(
        concat!(
            "<h2>Write a subject</h2>\n",
            "{problem}",
            "<form class=\"subject-form\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><label for=\"title\">Title</label>\n",
            "<input id=\"title\" name=\"title\" type=\"text\" required maxlength=\"120\"></p>\n",
            "<p><label for=\"body\">Text</label>\n",
            "<textarea id=\"body\" name=\"body\" rows=\"12\" cols=\"60\" required></textarea></p>\n",
            "<p><label for=\"tags\">Tags</label>\n",
            "<input id=\"tags\" name=\"tags\" type=\"text\" autocomplete=\"off\"> ",
            "<span class=\"hint\">Separated by commas</span></p>\n",
            "<p><label for=\"draft\">Keep it as a draft</label>\n",
            "<input id=\"draft\" name=\"draft\" type=\"checkbox\" value=\"yes\"></p>\n",
            "<p><button type=\"submit\">Write</button></p>\n",
            "</form>\n"
        ),
        problem = problem_paragraph(problem),
        action = escape(&subject_form_address(&section.slug)),
        token = escape(&chrome.token),
    )
}

pub fn subject_form_address(slug: &str) -> String {
    format!("/sections/{}/post", client::encode_path(slug))
}

fn remark_form_address(id: &str) -> String {
    under(id, "/comments")
}

pub fn reply_address(id: &str) -> String {
    under(id, "/reply")
}

pub fn remark_form_page(
    subject: &Subject,
    answered: Option<&Comment>,
    chrome: &Chrome,
    problem: Option<&str>,
) -> String {
    format!(
        concat!(
            "<h2>Answer</h2>\n",
            "<p class=\"byline\">Answering <a href=\"/topics/{id}\">{title}</a> ",
            "by <span class=\"writer\">{author}</span></p>\n",
            "{quote}",
            "{problem}",
            "<form class=\"remark-form\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "{parent}",
            "<p><label for=\"body\">Text</label>\n",
            "<textarea id=\"body\" name=\"body\" rows=\"10\" cols=\"60\" required></textarea></p>\n",
            "<p><button type=\"submit\">Answer</button></p>\n",
            "</form>\n"
        ),
        id = escape(&subject.id),
        title = escape(&subject.title),
        author = escape(&subject.author_username),
        quote = answered.map(quote_of).unwrap_or_default(),
        problem = problem_paragraph(problem),
        action = escape(&remark_form_address(&subject.id)),
        token = escape(&chrome.token),
        parent = match answered {
            Some(remark) => format!(
                "<input type=\"hidden\" name=\"parent_id\" value=\"{}\">\n",
                escape(&remark.id)
            ),
            None => String::new(),
        },
    )
}

pub fn subject_edit_page(subject: &Subject, chrome: &Chrome, problem: Option<&str>) -> String {
    format!(
        concat!(
            "<h2>Change a subject</h2>\n",
            "{problem}",
            "<form class=\"subject-form\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><label for=\"title\">Title</label>\n",
            "<input id=\"title\" name=\"title\" type=\"text\" required maxlength=\"120\" ",
            "value=\"{title}\"></p>\n",
            "<p><label for=\"body\">Text</label>\n",
            "<textarea id=\"body\" name=\"body\" rows=\"12\" cols=\"60\" required>",
            "{body}</textarea></p>\n",
            "<p><label for=\"tags\">Tags</label>\n",
            "<input id=\"tags\" name=\"tags\" type=\"text\" autocomplete=\"off\" ",
            "value=\"{tags}\"> ",
            "<span class=\"hint\">Separated by commas</span></p>\n",
            "<p><label for=\"minor\">A small mend</label>\n",
            "<input id=\"minor\" name=\"minor\" type=\"checkbox\" value=\"yes\"></p>\n",
            "<p><button type=\"submit\">Change</button></p>\n",
            "</form>\n"
        ),
        problem = problem_paragraph(problem),
        action = escape(&subject_edit_address(&subject.id)),
        token = escape(&chrome.token),
        title = escape(&subject.title),
        body = escape(&subject.body),
        tags = escape(&subject.tags.join(", ")),
    )
}

pub fn subject_edit_address(id: &str) -> String {
    under(id, "/edit")
}

pub fn remark_edit_page(
    subject: &Subject,
    remark: &Comment,
    chrome: &Chrome,
    problem: Option<&str>,
) -> String {
    format!(
        concat!(
            "<h2>Change a remark</h2>\n",
            "<p class=\"byline\">In <a href=\"/topics/{topic}\">{title}</a> ",
            "by <span class=\"writer\">{author}</span></p>\n",
            "{problem}",
            "<form class=\"remark-form\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><label for=\"body\">Text</label>\n",
            "<textarea id=\"body\" name=\"body\" rows=\"10\" cols=\"60\" required>",
            "{body}</textarea></p>\n",
            "<p><button type=\"submit\">Change</button></p>\n",
            "</form>\n"
        ),
        topic = escape(&subject.id),
        title = escape(&subject.title),
        author = escape(&remark.author_username),
        problem = problem_paragraph(problem),
        action = escape(&remark_edit_address(&subject.id, &remark.id)),
        token = escape(&chrome.token),
        body = escape(&remark.body),
    )
}

pub fn remark_edit_address(topic: &str, remark: &str) -> String {
    under_remark(topic, remark, "/edit")
}

pub fn removal_page(subject: &Subject, chrome: &Chrome, problem: Option<&str>) -> String {
    removal_form(
        "Remove a subject",
        &removal_address(&subject.id),
        &chrome.token,
        problem,
        &format!(
            "<p class=\"byline\">Removing <a href=\"/topics/{id}\">{title}</a></p>\n",
            id = escape(&subject.id),
            title = escape(&subject.title),
        ),
    )
}

pub fn remark_removal_page(
    subject: &Subject,
    remark: &Comment,
    chrome: &Chrome,
    problem: Option<&str>,
) -> String {
    removal_form(
        "Remove a remark",
        &remark_removal_address(&subject.id, &remark.id),
        &chrome.token,
        problem,
        &format!(
            concat!(
                "<p class=\"byline\">Removing what <span class=\"writer\">{author}</span> ",
                "said in <a href=\"/topics/{topic}\">{title}</a></p>\n",
            ),
            author = escape(&remark.author_username),
            topic = escape(&subject.id),
            title = escape(&subject.title),
        ),
    )
}

fn removal_form(
    heading: &str,
    action: &str,
    token: &str,
    problem: Option<&str>,
    byline: &str,
) -> String {
    format!(
        concat!(
            "<h2>{heading}</h2>\n",
            "{byline}",
            "{problem}",
            "<form class=\"removal-form\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><label for=\"reason\">Why</label>\n",
            "<input id=\"reason\" name=\"reason\" type=\"text\" required maxlength=\"200\"></p>\n",
            "<p><button type=\"submit\">Remove</button></p>\n",
            "</form>\n"
        ),
        heading = escape(heading),
        byline = byline,
        problem = problem_paragraph(problem),
        action = escape(action),
        token = escape(token),
    )
}

fn removal_address(id: &str) -> String {
    under(id, "/delete")
}

pub fn removal_form_address(id: &str) -> String {
    under(id, "/remove")
}

fn remark_removal_address(topic: &str, remark: &str) -> String {
    under_remark(topic, remark, "/delete")
}

pub fn remark_removal_form_address(topic: &str, remark: &str) -> String {
    under_remark(topic, remark, "/remove")
}

pub fn restore_page(subject: &Subject, chrome: &Chrome, problem: Option<&str>) -> String {
    restore_form(
        "Bring a subject back",
        &restore_address(&subject.id),
        &chrome.token,
        problem,
        &format!(
            "<p class=\"byline\">Bringing <a href=\"/topics/{id}\">{title}</a> back</p>\n",
            id = escape(&subject.id),
            title = escape(&subject.title),
        ),
    )
}

pub fn remark_restore_page(
    subject: &Subject,
    remark: &Comment,
    chrome: &Chrome,
    problem: Option<&str>,
) -> String {
    restore_form(
        "Bring a remark back",
        &remark_restore_address(&subject.id, &remark.id),
        &chrome.token,
        problem,
        &format!(
            concat!(
                "<p class=\"byline\">Bringing back what <span class=\"writer\">{author}</span> ",
                "said in <a href=\"/topics/{topic}\">{title}</a></p>\n",
            ),
            author = escape(&remark.author_username),
            topic = escape(&subject.id),
            title = escape(&subject.title),
        ),
    )
}

fn restore_form(
    heading: &str,
    action: &str,
    token: &str,
    problem: Option<&str>,
    byline: &str,
) -> String {
    format!(
        concat!(
            "<h2>{heading}</h2>\n",
            "{byline}",
            "{problem}",
            "<form class=\"restore-form\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><button type=\"submit\">Bring back</button></p>\n",
            "</form>\n"
        ),
        heading = escape(heading),
        byline = byline,
        problem = problem_paragraph(problem),
        action = escape(action),
        token = escape(token),
    )
}

pub fn restore_address(id: &str) -> String {
    under(id, "/restore")
}

pub fn remark_restore_address(topic: &str, remark: &str) -> String {
    under_remark(topic, remark, "/restore")
}

pub fn history_page(subject: &Subject, versions: &[Version]) -> String {
    let mut out = format!(
        concat!(
            "<h2>What changed</h2>\n",
            "<p class=\"byline\">Versions of <a href=\"/topics/{id}\">{title}</a></p>\n",
        ),
        id = escape(&subject.id),
        title = escape(&subject.title),
    );
    if versions.is_empty() {
        out.push_str("<p>Nothing was changed here yet.</p>\n");
        return out;
    }
    out.push_str("<ol class=\"versions\">\n");
    for version in versions {
        out.push_str(&format!(
            concat!(
                "<li><a href=\"{address}\"><time datetime=\"{stamp}\">{shown}</time></a> ",
                "by <span class=\"writer\">{editor}</span></li>\n",
            ),
            address = escape(&version_address(&subject.id, &version.id)),
            stamp = escape(&version.written_at),
            shown = escape(&shown_date(&version.written_at)),
            editor = escape(&version.editor),
        ));
    }
    out.push_str("</ol>\n");
    out
}

pub fn history_address(id: &str) -> String {
    under(id, "/history")
}

pub fn difference_page(subject: &Subject, version: &Version, changes: &[Change]) -> String {
    let mut out = format!(
        concat!(
            "<h2>What changed at {shown}</h2>\n",
            "<p class=\"byline\"><span class=\"writer\">{editor}</span> in ",
            "<a href=\"/topics/{id}\">{title}</a></p>\n",
        ),
        shown = escape(&shown_date(&version.written_at)),
        editor = escape(&version.editor),
        id = escape(&subject.id),
        title = escape(&subject.title),
    );
    if changes.is_empty() {
        out.push_str("<p>Nothing is different in this version.</p>\n");
    } else {
        out.push_str("<ul class=\"changes\">\n");
        for change in changes {
            out.push_str(&format!(
                "<li class=\"change\"><span class=\"kind\">{kind}</span> {line}</li>\n",
                kind = escape(&change.kind),
                line = escape(&change.line),
            ));
        }
        out.push_str("</ul>\n");
    }
    out.push_str(&format!(
        "<p><a href=\"{history}\">Back to what changed</a></p>\n",
        history = escape(&history_address(&subject.id)),
    ));
    out
}

pub fn version_address(id: &str, version: &str) -> String {
    format!(
        "/topics/{}/history/{}",
        client::encode_path(id),
        client::encode_path(version)
    )
}
