use super::*;

pub fn subject_page(subject: &Subject, comments: &Paged<Comment>, view: &SubjectView) -> String {
    let mut out = format!(
        concat!(
            "<article class=\"subject\">\n",
            "<h2>{title}</h2>\n",
            "<p class=\"byline\">Written by <span class=\"writer\">{author}</span> at ",
            "<time datetime=\"{stamp}\">{shown}</time> in ",
            "<a href=\"/sections/{section}\">{section}</a>{marks}</p>\n",
            "<div class=\"remark-text\">{body}</div>\n",
            "<p class=\"tags\">Tags: {tags}</p>\n",
            "{pictures}",
            "{actions}",
            "{life}",
            "{poll}",
            "{reactions}",
            "{report}",
            "<p class=\"links\"><a href=\"{history}\">What changed</a> ",
            "<a href=\"{gallery}\">Pictures</a> ",
            "<a href=\"/sections/{section}\">Back to the section</a></p>\n",
            "</article>\n",
            "<h3>{count}</h3>\n",
        ),
        title = escape(&subject.title),
        author = escape(&subject.author_username),
        stamp = escape(&subject.created_at),
        shown = escape(&shown_date(&subject.created_at)),
        section = escape(&subject.section_slug),
        marks = subject_marks(subject),
        body = markup::render(&subject.body),
        tags = tag_links(&subject.tags),
        pictures = subject_pictures(subject, view),
        gallery = escape(&pictures_address(&subject.id)),
        actions = subject_actions(subject, view),
        life = subject_life(subject, view),
        poll = subject_poll(subject, view),
        reactions = reaction_bar(&ReactionView {
            action: react_address(&subject.id),
            clear: clear_reaction_address(&subject.id),
            counts: view.reactions.as_ref(),
            token: &view.token,
            holding: view.holding,
        }),
        history = escape(&history_address(&subject.id)),
        count = escape(&remark_count(comments.page.total)),
        report = subject_report(subject, view),
    );
    out.push_str(&comment_list(&comments.items, view));
    out.push_str(&pager(
        &format!("/topics/{}", client::encode_path(&subject.id)),
        &comments.page,
    ));
    out
}

pub fn picture_page(subject: &Subject, pictures: &[Image], chrome: &Chrome) -> String {
    let mut out = format!(
        concat!(
            "<h2>Pictures of {title}</h2>\n",
            "<p class=\"links\"><a href=\"{subject}\">Back to the subject</a></p>\n",
        ),
        title = escape(&subject.title),
        subject = escape(&subject_address(&subject.id)),
    );
    if pictures.is_empty() {
        out.push_str("<p>No pictures here yet.</p>\n");
    } else {
        out.push_str("<ul class=\"pictures\">\n");
        for picture in pictures {
            out.push_str(&format!(
                concat!(
                    "<li><img src=\"{src}\" alt=\"A picture put up by {by}\"> ",
                    "<span class=\"byline\">by <span class=\"writer\">{by}</span></span>",
                    " <form class=\"inline\" method=\"post\" action=\"{action}\">",
                    "<input type=\"hidden\" name=\"token\" value=\"{token}\">",
                    "<button type=\"submit\">Take down</button></form></li>\n",
                ),
                src = escape(&picture_address(&subject.id, &picture.id)),
                by = escape(&picture.uploaded_by),
                action = escape(&picture_removal_address(&subject.id, &picture.id)),
                token = escape(&chrome.token),
            ));
        }
        out.push_str("</ul>\n");
    }
    out.push_str(&format!(
        concat!(
            "<form class=\"picture-form\" method=\"post\" enctype=\"multipart/form-data\" ",
            "action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><label for=\"picture\">A picture</label>\n",
            "<input id=\"picture\" name=\"picture\" type=\"file\" accept=\"image/*\" required></p>\n",
            "<p><button type=\"submit\">Put up</button></p>\n",
            "</form>\n",
        ),
        action = escape(&pictures_address(&subject.id)),
        token = escape(&chrome.token),
    ));
    out
}

pub fn subject_address(id: &str) -> String {
    under(id, "")
}

pub fn pictures_address(id: &str) -> String {
    under(id, "/images")
}

fn subject_pictures(subject: &Subject, view: &SubjectView) -> String {
    if view.pictures.is_empty() {
        return String::new();
    }
    let mut out = String::from("<ul class=\"pictures\">\n");
    for picture in &view.pictures {
        out.push_str(&format!(
            concat!(
                "<li><img src=\"{src}\" alt=\"A picture put up by {by}\"> ",
                "<span class=\"byline\">by <span class=\"writer\">{by}</span></span>{take}</li>\n",
            ),
            src = escape(&picture_address(&subject.id, &picture.id)),
            by = escape(&picture.uploaded_by),
            take = match view.holding {
                true => format!(
                    concat!(
                        " <form class=\"inline\" method=\"post\" action=\"{action}\">",
                        "<input type=\"hidden\" name=\"token\" value=\"{token}\">",
                        "<button type=\"submit\">Take down</button></form>",
                    ),
                    action = escape(&picture_removal_address(&subject.id, &picture.id)),
                    token = escape(&view.token),
                ),
                false => String::new(),
            },
        ));
    }
    out.push_str("</ul>\n");
    out
}

fn subject_poll(subject: &Subject, view: &SubjectView) -> String {
    let Some(poll) = view.poll.as_ref() else {
        return match view.holding && view.writer {
            true => format!(
                "<p class=\"links\"><a href=\"{}\">Put a poll up</a></p>\n",
                escape(&poll_form_address(&subject.id))
            ),
            false => String::new(),
        };
    };
    let mut out = format!(
        "<section class=\"poll\">\n<h3>{question}</h3>\n",
        question = escape(&poll.question),
    );
    if view.holding {
        out.push_str(&format!(
            "<form method=\"post\" action=\"{action}\">\n<input type=\"hidden\" name=\"token\" value=\"{token}\">\n<ul class=\"options\">\n",
            action = escape(&vote_address(&subject.id)),
            token = escape(&view.token),
        ));
        for option in &poll.options {
            out.push_str(&format!(
                concat!(
                    "<li><button type=\"submit\" name=\"option\" value=\"{id}\"{mine}>",
                    "{text} ({votes}){said}</button></li>\n",
                ),
                id = escape(&option.id),
                mine = match poll.mine.as_deref() == Some(option.id.as_str()) {
                    true => " class=\"mine\"",
                    false => "",
                },
                said = match poll.mine.as_deref() == Some(option.id.as_str()) {
                    true => YOURS,
                    false => "",
                },
                text = escape(&option.text),
                votes = option.votes,
            ));
        }
        out.push_str("</ul>\n</form>\n");
    } else {
        out.push_str("<ul class=\"options\">\n");
        for option in &poll.options {
            out.push_str(&format!(
                "<li><button type=\"button\" disabled>{text} ({votes})</button></li>\n",
                text = escape(&option.text),
                votes = option.votes,
            ));
        }
        out.push_str("</ul>\n");
    }
    out.push_str(&format!(
        "<p class=\"byline\">{total}</p>\n</section>\n",
        total = escape(&vote_count(poll.total_votes)),
    ));
    out
}

fn vote_count(total: u64) -> String {
    match total {
        1 => "1 vote".to_owned(),
        other => format!("{other} votes"),
    }
}

const YOURS: &str = " <span class=\"mark\">yours</span>";

pub(super) struct ReactionView<'a> {
    pub action: String,
    pub clear: String,
    pub counts: Option<&'a Reactions>,
    pub token: &'a str,
    pub holding: bool,
}

pub(super) fn reaction_bar(view: &ReactionView<'_>) -> String {
    let mine = view
        .counts
        .and_then(|reactions| reactions.mine.as_deref())
        .unwrap_or_default();
    let mut out = String::from("<div class=\"reactions\">\n");
    for kind in REACTIONS {
        let count = view
            .counts
            .and_then(|reactions| {
                reactions
                    .counts
                    .iter()
                    .find(|found| found.kind == kind)
                    .map(|found| found.count)
            })
            .unwrap_or(0);
        let label = format!("{kind} {count}");
        out.push_str(&match view.holding {
            true => {
                let (action, mine, said) = match mine == kind {
                    true => (&view.clear, " class=\"reaction mine\"", YOURS),
                    false => (&view.action, " class=\"reaction\"", ""),
                };
                format!(
                    concat!(
                        "<form class=\"inline\" method=\"post\" action=\"{action}\">",
                        "<input type=\"hidden\" name=\"token\" value=\"{token}\">",
                        "<input type=\"hidden\" name=\"kind\" value=\"{kind}\">",
                        "<button type=\"submit\"{mine}>{label}{said}</button></form>",
                    ),
                    action = escape(action),
                    token = escape(view.token),
                    kind = escape(kind),
                    mine = mine,
                    said = said,
                    label = escape(&label),
                )
            }
            false => format!(
                "<button type=\"button\" class=\"reaction\" disabled>{label}</button>",
                label = escape(&label),
            ),
        });
    }
    out.push_str("</div>\n");
    out
}

pub fn poll_form_address(id: &str) -> String {
    under(id, "/poll/new")
}

fn vote_address(id: &str) -> String {
    under(id, "/poll/vote")
}

fn react_address(id: &str) -> String {
    under(id, "/react")
}

fn clear_reaction_address(id: &str) -> String {
    under(id, "/reactions/clear")
}

pub(super) fn remark_react_address(topic_id: &str, remark_id: &str) -> String {
    under_remark(topic_id, remark_id, "/react")
}

pub(super) fn remark_clear_address(topic_id: &str, remark_id: &str) -> String {
    under_remark(topic_id, remark_id, "/reactions/clear")
}

pub fn poll_form_page(subject: &Subject, chrome: &Chrome, problem: Option<&str>) -> String {
    format!(
        concat!(
            "<h2>A poll on {title}</h2>\n",
            "{problem}",
            "<form class=\"panel\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><label for=\"question\">The question</label>\n",
            "<input id=\"question\" name=\"question\" type=\"text\" maxlength=\"200\" required></p>\n",
            "<p><label for=\"options\">The ways to answer, one on each line</label>\n",
            "<textarea id=\"options\" name=\"options\" rows=\"4\" required></textarea></p>\n",
            "<p><button type=\"submit\">Put up</button></p>\n",
            "</form>\n",
            "<p class=\"links\"><a href=\"{subject}\">Back to the subject</a></p>\n",
        ),
        title = escape(&subject.title),
        problem = problem_paragraph(problem),
        action = escape(&poll_create_address(&subject.id)),
        token = escape(&chrome.token),
        subject = escape(&subject_address(&subject.id)),
    )
}

fn poll_create_address(id: &str) -> String {
    under(id, "/poll")
}

fn subject_life(subject: &Subject, view: &SubjectView) -> String {
    if !view.holding {
        return String::new();
    }
    let mut out = String::new();
    if (subject.pending || subject.draft) && (view.writer || view.moderator()) {
        out.push_str(&flag_form(
            &publish_address(&subject.id),
            &view.token,
            "",
            "Publish",
        ));
    }
    if view.moderator() {
        out.push_str(&flag_form(
            &sticky_address(&subject.id),
            &view.token,
            match subject.sticky {
                true => "no",
                false => "yes",
            },
            match subject.sticky {
                true => "Unpin",
                false => "Pin",
            },
        ));
        out.push_str(&flag_form(
            &front_address(&subject.id),
            &view.token,
            match subject.off_front {
                true => "yes",
                false => "no",
            },
            match subject.off_front {
                true => "Put on the front page",
                false => "Keep off the front page",
            },
        ));
        out.push_str(&flag_form(
            &commit_address(&subject.id),
            &view.token,
            match subject.pending {
                true => "yes",
                false => "no",
            },
            match subject.pending {
                true => "Commit",
                false => "Commit no more",
            },
        ));
        out.push_str(&format!(
            concat!(
                "<form class=\"inline\" method=\"post\" action=\"{action}\">\n",
                "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
                "<label for=\"postscore\">Score</label>\n",
                "<input id=\"postscore\" name=\"score\" type=\"number\" value=\"{score}\">\n",
                "<button type=\"submit\">Set</button>\n",
                "</form>\n",
            ),
            action = escape(&postscore_address(&subject.id)),
            token = escape(&view.token),
            score = subject.postscore,
        ));
        if !view.groups.is_empty() {
            out.push_str(&format!(
                concat!(
                    "<form class=\"inline\" method=\"post\" action=\"{action}\">\n",
                    "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
                    "<label for=\"group\">Move to</label>\n",
                    "<select id=\"group\" name=\"group\">{options}</select>\n",
                    "<button type=\"submit\">Move</button>\n",
                    "</form>\n",
                ),
                action = escape(&move_address(&subject.id)),
                token = escape(&view.token),
                options = group_options(&view.groups, subject.group_slug.as_deref()),
            ));
        }
    }
    if view.moderator() || view.writer {
        out.push_str(&flag_form(
            &resolved_address(&subject.id),
            &view.token,
            match subject.resolved {
                true => "no",
                false => "yes",
            },
            match subject.resolved {
                true => "Open again",
                false => "Mark resolved",
            },
        ));
    }
    if out.is_empty() {
        return String::new();
    }
    format!("<div class=\"life\">\n{out}</div>\n")
}

fn flag_form(action: &str, token: &str, on: &str, label: &str) -> String {
    format!(
        concat!(
            "<form class=\"inline\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "{flag}<button type=\"submit\">{label}</button>\n",
            "</form>\n",
        ),
        action = escape(action),
        token = escape(token),
        flag = match on.is_empty() {
            true => String::new(),
            false => format!("<input type=\"hidden\" name=\"on\" value=\"{on}\">\n"),
        },
        label = escape(label),
    )
}

fn group_options(groups: &[Group], chosen: Option<&str>) -> String {
    let mut out = String::new();
    for group in groups {
        out.push_str(&format!(
            "<option value=\"{slug}\"{picked}>{name}</option>",
            slug = escape(&group.slug),
            picked = match chosen == Some(group.slug.as_str()) {
                true => " selected",
                false => "",
            },
            name = escape(&group.name),
        ));
    }
    out
}

fn publish_address(id: &str) -> String {
    under(id, "/publish")
}

fn sticky_address(id: &str) -> String {
    under(id, "/sticky")
}

fn front_address(id: &str) -> String {
    under(id, "/front")
}

fn commit_address(id: &str) -> String {
    under(id, "/commit")
}

fn postscore_address(id: &str) -> String {
    under(id, "/score")
}

fn move_address(id: &str) -> String {
    under(id, "/group")
}

fn resolved_address(id: &str) -> String {
    under(id, "/resolved")
}

fn picture_address(topic_id: &str, image_id: &str) -> String {
    under_picture(topic_id, image_id, "")
}

fn picture_removal_address(topic_id: &str, image_id: &str) -> String {
    under_picture(topic_id, image_id, "/remove")
}

fn subject_actions(subject: &Subject, view: &SubjectView) -> String {
    if !view.holding && !view.answering {
        return String::new();
    }
    let mut links = vec![format!(
        "<a href=\"{}\">Answer</a>",
        escape(&reply_address(&subject.id))
    )];
    if !view.holding {
        return format!("<p class=\"actions\">{}</p>\n", links.join(" "));
    }
    links.push(format!(
        "<a href=\"{}\">Change</a>",
        escape(&subject_edit_address(&subject.id))
    ));
    links.push(match subject.deleted {
        true => format!(
            "<a href=\"{}\">Bring back</a>",
            escape(&restore_address(&subject.id))
        ),
        false => format!(
            "<a href=\"{}\">Remove</a>",
            escape(&removal_form_address(&subject.id))
        ),
    });
    format!("<p class=\"actions\">{}</p>\n", links.join(" "))
}
