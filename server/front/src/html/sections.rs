use super::*;

pub fn section_list(sections: &[Section]) -> String {
    if sections.is_empty() {
        return "<p class=\"none\">No sections yet.</p>\n".to_owned();
    }
    let mut out = String::from(
        "<div class=\"scroll\" tabindex=\"0\">\n<table class=\"sections\">\n<caption>Sections</caption>\n<thead>\n<tr><th scope=\"col\">Section</th><th scope=\"col\">Address</th><th scope=\"col\">May post</th></tr>\n</thead>\n<tbody>\n",
    );
    for section in sections {
        out.push_str(&format!(
            "<tr><th scope=\"row\"><a href=\"/sections/{slug}\">{title}</a></th><td><code>{slug}</code></td><td>{may_post}</td></tr>\n",
            slug = escape(&section.slug),
            title = escape(&section.title),
            may_post = if section.may_post { "yes" } else { "no" },
        ));
    }
    out.push_str("</tbody>\n</table>\n</div>\n");
    out
}

pub fn topic_list(section: &Section, topics: &Paged<Topic>) -> String {
    let mut out = format!(
        "<h2>{title}</h2>\n<div class=\"scroll\" tabindex=\"0\">\n<table class=\"topics\">\n<caption>{count}</caption>\n<thead>\n<tr><th scope=\"col\">Subject</th><th scope=\"col\">Written by</th><th scope=\"col\">Written at</th><th scope=\"col\">Tags</th></tr>\n</thead>\n<tbody>\n",
        title = escape(&section.title),
        count = escape(&subject_count(topics.page.total)),
    );
    if topics.items.is_empty() {
        out.push_str("<tr><td colspan=\"4\">No subjects here yet.</td></tr>\n");
    }
    out.push_str(&topic_rows(&topics.items));
    out.push_str("</tbody>\n</table>\n</div>\n");
    out.push_str(&feed_link(
        &section_feed_address(&section.slug),
        "The feed of this section",
    ));
    out.push_str(&pager(
        &format!("/sections/{}", client::encode_path(&section.slug)),
        &topics.page,
    ));
    out
}

fn section_feed_address(slug: &str) -> String {
    format!("/sections/{}/feed", client::encode_path(slug))
}

fn tag_feed_address(name: &str) -> String {
    format!("/tags/{}/feed", client::encode_path(name))
}

fn feed_link(address: &str, words: &str) -> String {
    format!(
        "<p class=\"feed\"><a href=\"{address}\" type=\"application/atom+xml\">{words}</a></p>\n",
        address = escape(address),
        words = escape(words),
    )
}

pub(super) fn topic_rows(topics: &[Topic]) -> String {
    let mut out = String::new();
    for topic in topics {
        out.push_str(&format!(
            "<tr><th scope=\"row\"><a href=\"/topics/{id}\">{title}</a>{marks}</th><td>{author}</td><td><time datetime=\"{stamp}\">{shown}</time></td><td>{tags}</td></tr>\n",
            id = escape(&topic.id),
            title = escape(&topic.title),
            marks = marks(topic),
            author = escape(&topic.author_username),
            stamp = escape(&topic.created_at),
            shown = escape(&shown_date(&topic.created_at)),
            tags = tag_links(&topic.tags),
        ));
    }
    out
}

pub fn tag_page(tag: &Tag, topics: &Paged<Topic>, chrome: &Chrome) -> String {
    let mut out = format!("<h2>{slug}</h2>\n", slug = escape(&tag.slug),);
    if let Some(words) = tag.description.as_deref() {
        out.push_str(&format!(
            "<p class=\"tag-words\">{words}</p>\n",
            words = escape(words),
        ));
    }
    if let Some(means) = tag.means.as_deref() {
        out.push_str(&format!(
            concat!("<p class=\"tag-means\">Means <a href=\"/tags/{means}\">{shown}</a>.</p>\n",),
            means = escape(means),
            shown = escape(means),
        ));
    }
    if chrome.account_name().is_some() {
        out.push_str(&follow_form(chrome, tag));
        out.push_str(&describe_form(chrome, tag));
    }
    out.push_str(&format!(
        "<h3>{count}</h3>\n",
        count = escape(&subject_count(topics.page.total))
    ));
    out.push_str("<div class=\"scroll\" tabindex=\"0\">\n<table class=\"topics\">\n<thead>\n<tr><th scope=\"col\">Subject</th><th scope=\"col\">Written by</th><th scope=\"col\">Written at</th><th scope=\"col\">Tags</th></tr>\n</thead>\n<tbody>\n");
    if topics.items.is_empty() {
        out.push_str("<tr><td colspan=\"4\">No subject carries this tag yet.</td></tr>\n");
    }
    out.push_str(&topic_rows(&topics.items));
    out.push_str("</tbody>\n</table>\n</div>\n");
    out.push_str(&feed_link(
        &tag_feed_address(&tag.slug),
        "The feed of this tag",
    ));
    out.push_str(&pager(
        &format!("/tags/{}", client::encode_path(&tag.slug)),
        &topics.page,
    ));
    out
}

fn follow_form(chrome: &Chrome, tag: &Tag) -> String {
    format!(
        concat!(
            "<form class=\"follow\" method=\"post\" action=\"/tags/{slug}/{doing}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<button type=\"submit\">{words}</button>\n",
            "</form>\n",
        ),
        slug = escape(&tag.slug),
        doing = if tag.following { "unfollow" } else { "follow" },
        token = escape(&chrome.token),
        words = if tag.following {
            "Leave this tag"
        } else {
            "Follow this tag"
        },
    )
}

fn describe_form(chrome: &Chrome, tag: &Tag) -> String {
    format!(
        concat!(
            "<form class=\"describe\" method=\"post\" action=\"/tags/{slug}/describe\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><label for=\"description\">What it is for</label>\n",
            "<input id=\"description\" name=\"description\" type=\"text\" ",
            "value=\"{words}\" maxlength=\"200\"></p>\n",
            "<p><label for=\"means\">The tag it means</label>\n",
            "<input id=\"means\" name=\"means\" type=\"text\" value=\"{means}\" ",
            "maxlength=\"64\"></p>\n",
            "<p><button type=\"submit\">Say it</button></p>\n",
            "</form>\n",
        ),
        slug = escape(&tag.slug),
        token = escape(&chrome.token),
        words = escape(tag.description.as_deref().unwrap_or("")),
        means = escape(tag.means.as_deref().unwrap_or("")),
    )
}

pub(super) fn subject_count(total: u64) -> String {
    match total {
        1 => "1 subject".to_owned(),
        other => format!("{other} subjects"),
    }
}

pub(super) fn marks(topic: &Topic) -> String {
    let mut marks = Vec::new();
    if topic.sticky {
        marks.push("pinned");
    }
    if topic.resolved {
        marks.push("resolved");
    }
    if topic.pending {
        marks.push("awaiting a look");
    }
    if topic.draft {
        marks.push("draft");
    }
    if topic.deleted {
        marks.push("removed");
    }
    if marks.is_empty() {
        return String::new();
    }
    let words: Vec<String> = marks.iter().map(|word| word.to_string()).collect();
    mark_spans(&words)
}

pub(super) fn mark_spans(words: &[String]) -> String {
    if words.is_empty() {
        return String::new();
    }
    let spans: Vec<String> = words
        .iter()
        .map(|word| format!("<span class=\"mark\">{}</span>", escape(word)))
        .collect();
    format!(" <span class=\"marks\">{}</span>", spans.join(" "))
}

pub(super) fn tag_links(tags: &[String]) -> String {
    if tags.is_empty() {
        return "<span class=\"none\">none</span>".to_owned();
    }
    tags.iter()
        .map(|tag| {
            format!(
                "<a class=\"tag\" href=\"/tags/{tag}\">{shown}</a>",
                tag = escape(tag),
                shown = escape(tag),
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn pager(address: &str, page: &PageInfo) -> String {
    let base = escape(address);
    let mut out = format!(
        "<nav class=\"pager\" aria-label=\"Pager\">\n<p>Page {number} of {pages}</p>\n<ul>\n",
        number = page.number,
        pages = page.total_pages,
    );
    if page.has_previous {
        out.push_str(&format!(
            "<li><a rel=\"prev\" href=\"{base}?page={previous}\">Previous page</a></li>\n",
            previous = page.number.saturating_sub(1),
        ));
    }
    if page.has_next {
        out.push_str(&format!(
            "<li><a rel=\"next\" href=\"{base}?page={next}\">Next page</a></li>\n",
            next = page.number.saturating_add(1),
        ));
    }
    out.push_str("</ul>\n</nav>\n");
    out
}
