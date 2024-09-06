use super::*;

pub fn bookmarks_page(topics: &Paged<Topic>) -> String {
    kept_page(
        "Bookmarks",
        "/bookmarks",
        "Nothing has been kept yet.",
        topics,
    )
}

pub fn watched_page(topics: &Paged<Topic>) -> String {
    kept_page("Watched", "/watched", "Nothing is watched yet.", topics)
}

pub fn notifications_page(
    notices: &Paged<Notification>,
    tags: &[String],
    chrome: &Chrome,
) -> String {
    let mut out = format!(
        "<h2>Notifications</h2>\n<h3>{count}</h3>\n",
        count = escape(&notice_count(notices.page.total)),
    );
    if notices.items.is_empty() {
        out.push_str("<p class=\"empty\">Nothing has happened yet.</p>\n");
    } else {
        out.push_str("<ol class=\"notices\">\n");
        for notice in &notices.items {
            out.push_str(&notice_item(notice, chrome));
        }
        out.push_str("</ol>\n");
        out.push_str(&pager("/notifications", &notices.page));
    }
    out.push_str("<h3>Followed tags</h3>\n");
    if tags.is_empty() {
        out.push_str("<p class=\"empty\">No tag is followed yet.</p>\n");
    } else {
        out.push_str(&format!(
            "<ul class=\"followed\">\n<li>{}</li>\n</ul>\n",
            tags.iter()
                .map(|tag| format!(
                    "<a href=\"/tags/{tag}\">{shown}</a>",
                    tag = escape(tag),
                    shown = escape(tag),
                ))
                .collect::<Vec<_>>()
                .join("</li>\n<li>")
        ));
    }
    out
}

fn notice_count(total: u64) -> String {
    match total {
        0 => "No notifications".to_owned(),
        1 => "1 notification".to_owned(),
        other => format!("{other} notifications"),
    }
}

pub(super) fn notice_item(notice: &Notification, chrome: &Chrome) -> String {
    let mut out = format!(
        concat!(
            "<li class=\"notice {state}\">\n",
            "<p class=\"what\">{new}<span class=\"actor\">{actor}</span> {did} in ",
            "<a href=\"/topics/{topic}\">{title}</a></p>\n",
            "<time datetime=\"{stamp}\">{shown}</time>\n",
        ),
        state = if notice.read { "read" } else { "unread" },
        new = if notice.read {
            ""
        } else {
            "<span class=\"mark\">new</span> "
        },
        actor = escape(&notice.actor_username),
        did = escape(&notice_words(&notice.kind)),
        topic = escape(&notice.topic_id),
        title = escape(&notice.topic_title),
        stamp = escape(&notice.created_at),
        shown = escape(&shown_date(&notice.created_at)),
    );
    if !notice.read {
        out.push_str(&format!(
            concat!(
                "<form class=\"mark-read\" method=\"post\" ",
                "action=\"/notifications/{id}/read\">\n",
                "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
                "<button type=\"submit\">Mark read</button>\n",
                "</form>\n",
            ),
            id = escape(&notice.id),
            token = escape(&chrome.token),
        ));
    }
    out.push_str("</li>\n");
    out
}

fn notice_words(kind: &str) -> String {
    match kind {
        "reply" => "answered".to_owned(),
        "comment" => "remarked".to_owned(),
        "watch" => "remarked".to_owned(),
        "mention" => "named this account".to_owned(),
        other => other.to_owned(),
    }
}

fn kept_page(heading: &str, address: &str, empty: &str, topics: &Paged<Topic>) -> String {
    let mut out = format!(
        concat!(
            "<h2>{heading}</h2>\n",
            "<h3>{count}</h3>\n",
            "<div class=\"scroll\" tabindex=\"0\">\n<table class=\"topics\">\n<thead>\n<tr><th scope=\"col\">Subject</th>",
            "<th scope=\"col\">Written by</th><th scope=\"col\">Written at</th>",
            "<th scope=\"col\">Tags</th></tr>\n</thead>\n<tbody>\n"
        ),
        heading = escape(heading),
        count = escape(&subject_count(topics.page.total)),
    );
    if topics.items.is_empty() {
        out.push_str(&format!(
            "<tr><td colspan=\"4\">{empty}</td></tr>\n",
            empty = escape(empty),
        ));
    }
    out.push_str(&topic_rows(&topics.items));
    out.push_str("</tbody>\n</table>\n</div>\n");
    out.push_str(&pager(address, &topics.page));
    out
}
