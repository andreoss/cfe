use super::*;

pub(super) fn remark_count(total: u64) -> String {
    match total {
        1 => "1 remark".to_owned(),
        other => format!("{other} remarks"),
    }
}

pub(super) fn subject_marks(subject: &Subject) -> String {
    let mut marks = Vec::new();
    if subject.sticky {
        marks.push("pinned".to_owned());
    }
    if subject.resolved {
        marks.push("resolved".to_owned());
    }
    if subject.pending {
        marks.push("awaiting a look".to_owned());
    }
    if subject.draft {
        marks.push("draft".to_owned());
    }
    if subject.minor {
        marks.push("minor".to_owned());
    }
    if subject.edited {
        marks.push("edited".to_owned());
    }
    if subject.deleted {
        marks.push(match &subject.deleted_reason {
            Some(reason) => format!("removed: {reason}"),
            None => "removed".to_owned(),
        });
    }
    if marks.is_empty() {
        return String::new();
    }
    format!(
        " <span class=\"marks\">({})</span>",
        escape(&marks.join(", "))
    )
}

pub(super) fn comment_list(comments: &[Comment], view: &SubjectView) -> String {
    let branches = client::thread(comments);
    if branches.is_empty() {
        return "<p>No remarks here yet.</p>\n".to_owned();
    }
    let mut out = String::from("<ol class=\"remarks\">\n");
    let mut before: Option<usize> = None;
    for branch in &branches {
        match before {
            None => {}
            Some(last) if branch.depth > last => out.push_str("<ol>\n"),
            Some(last) if branch.depth < last => {
                for _ in branch.depth..last {
                    out.push_str("</ol>\n</li>\n");
                }
                out.push_str("</li>\n");
            }
            Some(_) => out.push_str("</li>\n"),
        }
        out.push_str(&remark_item(
            &branch.comment,
            answered(&branch.comment, comments),
            view,
        ));
        before = Some(branch.depth);
    }
    if let Some(last) = before {
        for _ in 0..last {
            out.push_str("</ol>\n</li>\n");
        }
        out.push_str("</li>\n");
    }
    out.push_str("</ol>\n");
    out
}

pub(super) fn subject_report(subject: &Subject, view: &SubjectView) -> String {
    if !view.holding {
        return String::new();
    }
    report_form(
        "subject",
        &view.token,
        &report_address(&subject.id),
        "Report this subject",
    )
}

fn remark_item(comment: &Comment, answered: Option<&Comment>, view: &SubjectView) -> String {
    let out = format!(
        "<li class=\"remark\" id=\"remark-{id}\">\n<p class=\"byline\"><span class=\"writer\">{author}</span> <time datetime=\"{stamp}\">{shown}</time>{marks}</p>\n{quote}{body}\n{actions}{reactions}{report}",
        id = escape(&comment.id),
        author = escape(&comment.author_username),
        stamp = escape(&comment.created_at),
        shown = escape(&shown_date(&comment.created_at)),
        marks = comment_marks(comment),
        quote = answered.map(quote_of).unwrap_or_default(),
        body = remark_body(comment),
        actions = remark_actions(comment, view.holding),
        reactions = reaction_bar(&ReactionView {
            action: remark_react_address(&comment.topic_id, &comment.id),
            clear: remark_clear_address(&comment.topic_id, &comment.id),
            counts: view.remark_reactions.get(&comment.id),
            token: &view.token,
            holding: view.holding,
        }),
        report = remark_report(comment, view),
    );
    out
}

fn remark_report(comment: &Comment, view: &SubjectView) -> String {
    if !view.holding || comment.deleted {
        return String::new();
    }
    report_form(
        &format!("remark-{}", comment.id),
        &view.token,
        &remark_report_address(&comment.topic_id, &comment.id),
        "Report this remark",
    )
}

fn remark_actions(comment: &Comment, holding: bool) -> String {
    if !holding {
        return String::new();
    }
    if comment.deleted {
        return format!(
            "<p class=\"actions\"><a href=\"{}\">Bring back</a></p>\n",
            escape(&remark_restore_address(&comment.topic_id, &comment.id))
        );
    }
    format!(
        "<p class=\"actions\"><a href=\"{edit}\">Change</a> | <a href=\"{remove}\">Remove</a></p>\n",
        edit = escape(&remark_edit_address(&comment.topic_id, &comment.id)),
        remove = escape(&remark_removal_form_address(&comment.topic_id, &comment.id)),
    )
}

pub(super) fn answered<'a>(comment: &'a Comment, known: &'a [Comment]) -> Option<&'a Comment> {
    let parent = comment.parent_id.as_deref()?;
    known.iter().find(|other| other.id == parent)
}

pub(super) fn quote_of(parent: &Comment) -> String {
    let said = match (parent.ignored, parent.deleted, &parent.deleted_reason) {
        (true, _, _) => return String::new(),
        (false, true, Some(reason)) => format!("Removed: {reason}"),
        (false, true, None) => "Removed.".to_owned(),
        (false, false, _) => excerpt(&parent.body),
    };
    if said.is_empty() {
        return String::new();
    }
    format!(
        "<blockquote class=\"answer\"><p><a href=\"#remark-{id}\">{author} wrote</a>: {said}</p></blockquote>\n",
        id = escape(&parent.id),
        author = escape(&parent.author_username),
        said = escape(&said),
    )
}

const QUOTE_WORDS: usize = 120;

pub(super) fn excerpt(body: &str) -> String {
    let line = body
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    let cut: String = line.chars().take(QUOTE_WORDS).collect();
    if cut.chars().count() < line.chars().count() {
        format!("{cut}...")
    } else {
        cut
    }
}

fn remark_body(comment: &Comment) -> String {
    if comment.ignored {
        return "<div class=\"remark-text\">Kept from you.</div>".to_owned();
    }
    if comment.deleted {
        return match &comment.deleted_reason {
            Some(reason) => format!(
                "<div class=\"remark-text\">Removed: {}</div>",
                escape(reason)
            ),
            None => "<div class=\"remark-text\">Removed.</div>".to_owned(),
        };
    }
    format!(
        "<div class=\"remark-text\">{}</div>",
        markup::render(&comment.body)
    )
}

fn comment_marks(comment: &Comment) -> String {
    if !comment.edited {
        return String::new();
    }
    " <span class=\"marks\">(edited)</span>".to_owned()
}

pub(super) fn shown_date(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let shape = bytes.len() >= 16
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b'T'
        && bytes[13] == b':';
    match (shape, raw.get(..10), raw.get(11..16)) {
        (true, Some(day), Some(clock)) => format!("{day} {clock}"),
        _ => raw.to_owned(),
    }
}
