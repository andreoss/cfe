use super::*;

pub fn archive_page(months: &[ArchiveMonth]) -> String {
    if months.is_empty() {
        return concat!(
            "<h2>Archive</h2>\n",
            "<p class=\"empty\">Nothing has been written yet.</p>\n"
        )
        .to_owned();
    }
    let mut out = concat!(
        "<h2>Archive</h2>\n",
        "<div class=\"scroll\" tabindex=\"0\">\n<table class=\"archive\">\n<caption>Months and the subjects written in them</caption>\n",
        "<thead>\n<tr><th scope=\"col\">Month</th>",
        "<th scope=\"col\">Subjects</th></tr>\n</thead>\n<tbody>\n"
    )
    .to_owned();
    for month in months {
        out.push_str(&format!(
            "<tr><th scope=\"row\"><a href=\"{address}\">{name} {year}</a></th><td>{count}</td></tr>\n",
            address = escape(&archive_month_address(month.year, month.month)),
            name = month_name(month.month),
            year = month.year,
            count = escape(&subject_count(month.topics)),
        ));
    }
    out.push_str("</tbody>\n</table>\n</div>\n");
    out
}

pub fn month_title(year: i32, month: u8) -> String {
    format!("{} {}", month_name(month), year)
}

pub fn archive_month_page(year: i32, month: u8, topics: &Paged<Topic>) -> String {
    let mut out = format!(
        concat!(
            "<h2>{name} {year}</h2>\n",
            "<h3>{count}</h3>\n",
            "<div class=\"scroll\" tabindex=\"0\">\n<table class=\"topics\">\n<thead>\n<tr><th scope=\"col\">Subject</th>",
            "<th scope=\"col\">Written by</th><th scope=\"col\">Written at</th>",
            "<th scope=\"col\">Tags</th></tr>\n</thead>\n<tbody>\n"
        ),
        name = month_name(month),
        year = year,
        count = escape(&subject_count(topics.page.total)),
    );
    if topics.items.is_empty() {
        out.push_str("<tr><td colspan=\"4\">No subject was written in this month.</td></tr>\n");
    }
    out.push_str(&topic_rows(&topics.items));
    out.push_str("</tbody>\n</table>\n</div>\n");
    out.push_str(&archive_link());
    out.push_str(&pager(&archive_month_address(year, month), &topics.page));
    out
}

pub fn activity_page(hits: &[Hit]) -> String {
    let mut out = format!(
        "<h2>Activity</h2>\n<h3>{count}</h3>\n",
        count = escape(&entry_count(hits.len())),
    );
    if hits.is_empty() {
        out.push_str("<p class=\"none\">Nothing has been written yet.</p>\n");
        return out;
    }
    out.push_str("<ol class=\"hits\">\n");
    for hit in hits {
        out.push_str(&hit_item(hit));
    }
    out.push_str("</ol>\n");
    out
}

fn entry_count(total: usize) -> String {
    match total {
        1 => "1 entry".to_owned(),
        other => format!("{other} entries"),
    }
}

pub fn archive_month_address(year: i32, month: u8) -> String {
    format!("/archive/{year}/{month}")
}

fn archive_link() -> String {
    "<p class=\"back\"><a href=\"/archive\">The archive</a></p>\n".to_owned()
}

fn month_name(month: u8) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "",
    }
}

pub fn search_page(criteria: &Criteria, hits: Option<&[Hit]>) -> String {
    let mut out = format!(
        concat!(
            "<h2>Search</h2>\n",
            "<form class=\"search-form\" method=\"get\" action=\"/search\">\n",
            "<p><label for=\"q\">Words</label>\n",
            "<input id=\"q\" name=\"q\" type=\"search\" value=\"{words}\" required></p>\n",
            "<p><label for=\"scope\">Narrow to</label>\n",
            "<select id=\"scope\" name=\"scope\">{scopes}</select></p>\n",
            "<p><label for=\"order\">Order</label>\n",
            "<select id=\"order\" name=\"order\">{orders}</select></p>\n",
            "<p><button type=\"submit\">Search</button></p>\n",
            "</form>\n",
        ),
        words = escape(criteria.query()),
        scopes = scope_options(criteria.scope()),
        orders = order_options(criteria.order()),
    );
    let Some(hits) = hits else {
        return out;
    };
    out.push_str(&narrowing(criteria));
    out.push_str(&format!(
        "<h3>{count}</h3>\n",
        count = escape(&hit_count(hits.len())),
    ));
    if hits.is_empty() {
        out.push_str("<p class=\"none\">Nothing was written for those words.</p>\n");
        return out;
    }
    out.push_str("<ol class=\"hits\">\n");
    for hit in hits {
        out.push_str(&hit_item(hit));
    }
    out.push_str("</ol>\n");
    out
}

pub(super) fn narrowing(criteria: &Criteria) -> String {
    let mut kinds = String::from("<p class=\"kinds\">Narrow to:");
    for scope in Scope::ALL {
        kinds.push_str(&choice(
            &crate::search_address(&Criteria::new(criteria.query(), scope, criteria.order())),
            scope.words(),
            scope == criteria.scope(),
        ));
    }
    kinds.push_str("</p>\n");
    let mut orders = String::from("<p class=\"orders\">Order:");
    for order in Order::ALL {
        orders.push_str(&choice(
            &crate::search_address(&Criteria::new(criteria.query(), criteria.scope(), order)),
            order.words(),
            order == criteria.order(),
        ));
    }
    orders.push_str("</p>\n");
    format!("<nav class=\"narrowing\" aria-label=\"Narrowing\">\n{kinds}{orders}</nav>\n")
}

fn choice(address: &str, words: &str, current: bool) -> String {
    format!(
        " <a href=\"{address}\"{mark}>{words}</a>{said}",
        address = escape(address),
        mark = if current {
            " class=\"current\" aria-current=\"true\""
        } else {
            ""
        },
        said = if current {
            " <span class=\"mark\">current</span>"
        } else {
            ""
        },
        words = escape(words),
    )
}

fn hit_count(total: usize) -> String {
    match total {
        1 => "1 hit".to_owned(),
        other => format!("{other} hits"),
    }
}

fn scope_options(current: Scope) -> String {
    let mut out = String::new();
    for scope in Scope::ALL {
        out.push_str(&format!(
            "<option value=\"{name}\"{selected}>{words}</option>",
            name = scope.label(),
            words = escape(scope.words()),
            selected = if scope == current { " selected" } else { "" },
        ));
    }
    out
}

fn order_options(current: Order) -> String {
    let mut out = String::new();
    for order in Order::ALL {
        out.push_str(&format!(
            "<option value=\"{name}\"{selected}>{words}</option>",
            name = order.label(),
            words = escape(order.words()),
            selected = if order == current { " selected" } else { "" },
        ));
    }
    out
}

fn hit_item(hit: &Hit) -> String {
    match hit {
        Hit::Topic(topic) => format!(
            concat!(
                "<li class=\"hit hit-topic\"><span class=\"kind\">Subject</span> ",
                "<a href=\"/topics/{id}\">{title}</a> ",
                "<span class=\"byline\">by <span class=\"writer\">{author}</span> at ",
                "<time datetime=\"{stamp}\">{shown}</time> in ",
                "<a href=\"/sections/{section}\">{section}</a></span></li>\n",
            ),
            id = escape(&topic.id),
            title = escape(&topic.title),
            author = escape(&topic.author_username),
            stamp = escape(&topic.created_at),
            shown = escape(&shown_date(&topic.created_at)),
            section = escape(&topic.section_slug),
        ),
        Hit::Comment(remark) => format!(
            concat!(
                "<li class=\"hit hit-comment\"><span class=\"kind\">Remark</span> ",
                "<a href=\"/topics/{topic}#remark-{id}\">{said}</a> ",
                "<span class=\"byline\">by <span class=\"writer\">{author}</span> at ",
                "<time datetime=\"{stamp}\">{shown}</time></span></li>\n",
            ),
            topic = escape(&remark.topic_id),
            id = escape(&remark.id),
            said = escape(&excerpt(&remark.body)),
            author = escape(&remark.author_username),
            stamp = escape(&remark.created_at),
            shown = escape(&shown_date(&remark.created_at)),
        ),
    }
}
