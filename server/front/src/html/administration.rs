use super::*;

fn section_rename_address(slug: &str) -> String {
    format!("/admin/sections/{}/rename", client::encode_path(slug))
}

fn section_score_address(slug: &str) -> String {
    format!("/admin/sections/{}/score", client::encode_path(slug))
}

fn section_make_group_address(slug: &str) -> String {
    format!("/admin/sections/{}/groups", client::encode_path(slug))
}

fn group_rename_address(section: &str, group: &str) -> String {
    format!(
        "/admin/sections/{}/groups/{}/rename",
        client::encode_path(section),
        client::encode_path(group)
    )
}

pub fn admin_page(chrome: &Chrome, sections: &[SectionView], moderator: bool) -> String {
    let mut out = "<h2>Administration</h2>\n".to_owned();
    if !moderator {
        out.push_str("<p class=\"empty\">Only a moderator administers the board.</p>\n");
        return out;
    }
    out.push_str(&format!(
        concat!(
            "<h3>Make a section</h3>\n",
            "<form class=\"admin\" method=\"post\" action=\"/admin/sections\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<label for=\"section-slug\">Address</label>\n",
            "<input id=\"section-slug\" name=\"slug\" type=\"text\" required>\n",
            "<label for=\"section-title\">Title</label>\n",
            "<input id=\"section-title\" name=\"title\" type=\"text\" required>\n",
            "<button type=\"submit\">Make a section</button>\n",
            "</form>\n"
        ),
        token = escape(&chrome.token),
    ));
    if sections.is_empty() {
        out.push_str("<p class=\"empty\">No sections yet.</p>\n");
        return out;
    }
    for section in sections {
        out.push_str(&format!(
            "<section class=\"admin-section\">\n<h3>{title} <code>{slug}</code> &#183; it takes {score} to post</h3>\n",
            title = escape(&section.title),
            slug = escape(&section.slug),
            score = escape(&section.score),
        ));
        out.push_str(&form(
            &section_rename_address(&section.slug),
            "section-rename",
            "Rename to",
            "title",
            "Rename",
            chrome.token.as_str(),
        ));
        out.push_str(&form(
            &section_score_address(&section.slug),
            "section-score",
            "What it takes to post",
            "score",
            "Set the score",
            chrome.token.as_str(),
        ));
        out.push_str("<h4>Groups</h4>\n");
        if section.groups.is_empty() {
            out.push_str("<p class=\"empty\">No groups yet.</p>\n");
        } else {
            for group in &section.groups {
                out.push_str(&format!(
                    "<p class=\"admin-group\"><code>{slug}</code> {name}</p>\n",
                    slug = escape(&group.slug),
                    name = escape(&group.name),
                ));
                out.push_str(&form(
                    &group_rename_address(&section.slug, &group.slug),
                    "group-rename",
                    "Rename to",
                    "name",
                    "Rename",
                    chrome.token.as_str(),
                ));
            }
        }
        out.push_str(&format!(
            concat!(
                "<h4>Make a group</h4>\n",
                "<form class=\"admin\" method=\"post\" action=\"{action}\">\n",
                "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
                "<label for=\"group-name\">Group name</label>\n",
                "<input id=\"group-name\" name=\"name\" type=\"text\" required>\n",
                "<label for=\"group-slug\">Group address</label>\n",
                "<input id=\"group-slug\" name=\"slug\" type=\"text\" required>\n",
                "<button type=\"submit\">Make a group</button>\n",
                "</form>\n",
            ),
            action = escape(&section_make_group_address(&section.slug)),
            token = escape(&chrome.token),
        ));
        out.push_str("</section>\n");
    }
    out.push_str(&format!(
        concat!(
            "<h3>Maintenance</h3>\n",
            "<form class=\"admin\" method=\"post\" action=\"/admin/maintenance\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><button type=\"submit\">Run the maintenance</button></p>\n",
            "</form>\n"
        ),
        token = escape(&chrome.token),
    ));
    out
}

fn form(action: &str, id: &str, label: &str, name: &str, words: &str, token: &str) -> String {
    format!(
        concat!(
            "<form class=\"admin\" method=\"post\" action=\"{action}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<label for=\"{id}\">{label}</label>\n",
            "<input id=\"{id}\" name=\"{name}\" type=\"text\" required>\n",
            "<button type=\"submit\">{words}</button>\n",
            "</form>\n"
        ),
        action = escape(action),
        token = escape(token),
        id = escape(id),
        label = escape(label),
        name = escape(name),
        words = escape(words),
    )
}

pub fn invitation_page(chrome: &Chrome, required: bool, invitations: &Paged<Invitation>) -> String {
    let mut out = "<h2>Invitations</h2>\n".to_owned();
    out.push_str(if required {
        "<p class=\"state\">The board requires an invitation.</p>\n"
    } else {
        "<p class=\"state\">The board asks for no invitation.</p>\n"
    });
    out.push_str(&format!(
        concat!(
            "<form class=\"admin\" method=\"post\" action=\"/admin/invitations\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><button type=\"submit\">Issue an invitation</button></p>\n",
            "</form>\n"
        ),
        token = escape(&chrome.token),
    ));
    if invitations.items.is_empty() {
        out.push_str("<p class=\"empty\">No invitations yet.</p>\n");
    } else {
        out.push_str("<ol class=\"invitations\">\n");
        for invitation in &invitations.items {
            let state = match invitation.spent_by.as_deref() {
                Some(who) => format!("spent by {}", escape(who)),
                None if invitation.spent => "spent".to_owned(),
                None => "unused".to_owned(),
            };
            out.push_str(&format!(
                concat!(
                    "<li class=\"invitation\">\n",
                    "<p class=\"code\"><code>{code}</code></p>\n",
                    "<p class=\"when\">expires at <time datetime=\"{stamp}\">{shown}</time> &#183; {state}</p>\n",
                    "</li>\n"
                ),
                code = escape(&invitation.code),
                stamp = escape(&invitation.expires_at),
                shown = escape(&shown_date(&invitation.expires_at)),
                state = state,
            ));
        }
        out.push_str("</ol>\n");
    }
    out.push_str(&pager(ADMIN_INVITATIONS_ADDRESS, &invitations.page));
    out
}

fn block_lift_address(addr: &str) -> String {
    format!("/admin/blocks/{}/lift", client::encode_path(addr))
}

pub fn block_page(chrome: &Chrome, blocks: &[AddressBlock]) -> String {
    let mut out = "<h2>Address blocks</h2>\n".to_owned();
    out.push_str(&format!(
        concat!(
            "<h3>Block an address</h3>\n",
            "<form class=\"admin\" method=\"post\" action=\"/admin/blocks\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<label for=\"block-addr\">Address</label>\n",
            "<input id=\"block-addr\" name=\"addr\" type=\"text\" required>\n",
            "<label for=\"block-reason\">Why</label>\n",
            "<input id=\"block-reason\" name=\"reason\" type=\"text\" required>\n",
            "<label for=\"block-days\">Days (leave empty for no end)</label>\n",
            "<input id=\"block-days\" name=\"days\" type=\"text\">\n",
            "<button type=\"submit\">Block the address</button>\n",
            "</form>\n"
        ),
        token = escape(&chrome.token),
    ));
    if blocks.is_empty() {
        out.push_str("<p class=\"empty\">No address blocks yet.</p>\n");
        return out;
    }
    out.push_str("<ol class=\"blocks\">\n");
    for block in blocks {
        let ends = match block.until.as_deref() {
            Some(stamp) => format!(
                "until <time datetime=\"{stamp}\">{shown}</time>",
                stamp = escape(stamp),
                shown = escape(&shown_date(stamp))
            ),
            None => "with no end".to_owned(),
        };
        out.push_str(&format!(
            concat!(
                "<li class=\"block\">\n",
                "<p class=\"addr\"><code>{addr}</code></p>\n",
                "<p class=\"reason\">{reason}</p>\n",
                "<p class=\"when\">blocked at <time datetime=\"{stamp}\">{shown}</time> &#183; {ends} &#183; {mode}</p>\n",
                "<form class=\"inline\" method=\"post\" action=\"{lift}\">\n",
                "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
                "<button type=\"submit\">Lift</button>\n",
                "</form>\n",
                "</li>\n"
            ),
            addr = escape(&block.addr),
            reason = escape(&block.reason),
            stamp = escape(&block.blocked_at),
            shown = escape(&shown_date(&block.blocked_at)),
            ends = ends,
            mode = escape(&block.mode),
            lift = escape(&block_lift_address(&block.addr)),
            token = escape(&chrome.token),
        ));
    }
    out.push_str("</ol>\n");
    out
}
