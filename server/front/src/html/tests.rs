use super::*;

fn chrome(theme: Theme) -> Chrome {
    Chrome::new(theme, "token-value")
}

fn hit_topic(id: &str, title: &str, author: &str) -> Topic {
    Topic {
        id: id.to_owned(),
        section_slug: "general".to_owned(),
        title: title.to_owned(),
        author_username: author.to_owned(),
        created_at: "2024-06-07T10:11:12Z".to_owned(),
        tags: vec!["rust".to_owned()],
        sticky: false,
        resolved: false,
        deleted: false,
        pending: false,
        draft: false,
        postscore: 0,
    }
}

fn hit_comment(id: &str, topic_id: &str, body: &str) -> Comment {
    Comment {
        id: id.to_owned(),
        topic_id: topic_id.to_owned(),
        parent_id: None,
        body: body.to_owned(),
        author_username: "bob".to_owned(),
        created_at: "2024-06-08T09:08:07Z".to_owned(),
        deleted: false,
        deleted_reason: None,
        edited: false,
        ignored: false,
    }
}

fn section(slug: &str, title: &str, may_post: bool) -> Section {
    Section {
        slug: slug.to_owned(),
        title: title.to_owned(),
        topics_score: "anyone".to_owned(),
        may_post,
    }
}

fn profile(username: &str, bio: Option<&str>) -> Profile {
    Profile {
        id: "7f2c".to_owned(),
        username: username.to_owned(),
        bio: bio.map(|words| words.to_owned()),
        score: 12,
        role: "user".to_owned(),
    }
}

fn own(has_avatar: bool) -> ProfileView {
    ProfileView {
        own: true,
        has_avatar,
        ignored: None,
        ban: None,
        moderator: false,
        remark: None,
    }
}

#[test]
fn a_profile_page_tells_whether_one_ignores_the_account() {
    let page = profile_page(
        &chrome(Theme::Light),
        &profile("alice", None),
        &ProfileView {
            own: false,
            has_avatar: false,
            ignored: Some(true),
            ban: None,
            moderator: false,
            remark: None,
        },
        None,
    );
    assert!(page.contains("You ignore this account."), "{page}");
}

#[test]
fn a_profile_page_tells_a_moderator_about_a_ban() {
    let page = profile_page(
        &chrome(Theme::Light),
        &profile("alice", None),
        &ProfileView {
            own: false,
            has_avatar: false,
            ignored: Some(false),
            ban: Some(BanState {
                banned: true,
                reason: Some("spam".to_owned()),
                until: None,
            }),
            moderator: true,
            remark: None,
        },
        None,
    );
    assert!(page.contains("This account is banned for spam."), "{page}");
}

#[test]
fn a_warnings_page_carries_every_warning_and_the_way_to_acknowledge_them() {
    let warnings = vec![
        WarningView {
            reason: "spam".to_owned(),
            created_at: "2024-12-17T23:00:00Z".to_owned(),
            acknowledged: false,
        },
        WarningView {
            reason: "<script>".to_owned(),
            created_at: "2024-12-17T23:10:00Z".to_owned(),
            acknowledged: true,
        },
    ];
    let page = warnings_page(&chrome(Theme::Light), &warnings);
    assert!(page.contains("spam"), "{page}");
    assert!(page.contains("acknowledged"), "{page}");
    assert!(page.contains("open"), "{page}");
    assert!(page.contains("&lt;script&gt;"), "{page}");
    assert!(!page.contains("<script"), "{page}");
    assert!(
        page.contains("action=\"/me/warnings/acknowledge\""),
        "{page}"
    );
}

#[test]
fn a_warnings_page_with_nothing_to_acknowledge_offers_no_way() {
    let warnings = vec![WarningView {
        reason: "spam".to_owned(),
        created_at: "2024-12-17T23:00:00Z".to_owned(),
        acknowledged: true,
    }];
    let page = warnings_page(&chrome(Theme::Light), &warnings);
    assert!(!page.contains("me/warnings/acknowledge"), "{page}");
    let empty = warnings_page(&chrome(Theme::Light), &[]);
    assert!(empty.contains("No warnings"), "{empty}");
}

#[test]
fn a_profile_page_shows_the_name_the_standing_and_the_words() {
    let page = profile_page(
        &chrome(Theme::Light),
        &profile("alice", Some("Rust and forums.")),
        &own(false),
        None,
    );
    assert!(page.contains("<h2>alice</h2>"), "{page}");
    assert!(page.contains("Score 12 &#183; user"), "{page}");
    assert!(page.contains("<p>Rust and forums.</p>"), "{page}");
}

#[test]
fn words_the_account_wrote_about_itself_stay_words() {
    let page = profile_page(
        &chrome(Theme::Light),
        &profile("alice", Some("<script>alert(1)</script>")),
        &own(false),
        None,
    );
    assert!(!page.contains("<script"), "{page}");
    assert!(page.contains("&lt;script&gt;"), "{page}");
}

#[test]
fn an_account_without_words_says_so() {
    let page = profile_page(
        &chrome(Theme::Light),
        &profile("alice", None),
        &own(false),
        None,
    );
    assert!(page.contains("No words about themselves yet."), "{page}");
}

#[test]
fn the_form_to_change_the_words_is_offered_to_the_account_itself_only() {
    let alice = profile("alice", Some("hello"));
    let shown = profile_page(&chrome(Theme::Light), &alice, &own(false), None);
    assert!(shown.contains("action=\"/u/alice/bio\""), "{shown}");
    assert!(shown.contains("id=\"bio\" name=\"bio\""), "{shown}");
    assert!(shown.contains("value=\"token-value\""), "{shown}");
    assert!(shown.contains(">hello</textarea>"), "{shown}");
    let other = profile_page(
        &chrome(Theme::Light),
        &alice,
        &ProfileView {
            own: false,
            has_avatar: false,
            ignored: None,
            ban: None,
            moderator: false,
            remark: None,
        },
        None,
    );
    assert!(!other.contains("action=\"/u/alice/bio\""), "{other}");
}

#[test]
fn a_refused_bio_comes_back_on_the_form() {
    let page = profile_page(
        &chrome(Theme::Light),
        &profile("alice", None),
        &own(false),
        Some("bio too long"),
    );
    assert!(
        page.contains("<p class=\"problem\">bio too long</p>"),
        "{page}"
    );
}

#[test]
fn an_account_with_a_picture_shows_it_and_one_without_does_not() {
    let alice = profile("alice", None);
    let with = profile_page(&chrome(Theme::Light), &alice, &own(true), None);
    assert!(
        with.contains("<img class=\"avatar\" src=\"/u/alice/avatar\""),
        "{with}"
    );
    let without = profile_page(&chrome(Theme::Light), &alice, &own(false), None);
    assert!(!without.contains("class=\"avatar\""), "{without}");
}

#[test]
fn escaping_takes_the_markup_out_of_text() {
    assert_eq!(escape("a<b>&c\"d'e"), "a&lt;b&gt;&amp;c&quot;d&#39;e");
}

#[test]
fn a_page_is_a_whole_document_with_a_title_and_a_stylesheet() {
    let html = page(&chrome(Theme::Light), "Sections", "<p>body</p>");
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains("<html lang=\"en\" class=\"theme-light\">"));
    assert!(html.contains("<title>Sections &#183; Forum</title>"));
    assert!(html.contains("href=\"/static/style.css\""));
    assert!(html.contains("<p>body</p>"));
    assert!(html.ends_with("</html>\n"));
}

#[test]
fn a_page_shows_the_theme_it_was_rendered_with() {
    assert!(page(&chrome(Theme::Dark), "x", "").contains("class=\"theme-dark\""));
}

#[test]
fn a_section_list_offers_every_section_by_name() {
    let html = section_list(&[section("general", "General Talk", true)]);
    assert!(html.contains("href=\"/sections/general\""));
    assert!(html.contains("General Talk"));
    assert!(html.contains("<caption>Sections</caption>"));
    assert!(html.contains("<th scope=\"col\">May post</th>"));
}

#[test]
fn a_section_list_with_nothing_in_it_says_so() {
    assert_eq!(
        section_list(&[]),
        "<p class=\"none\">No sections yet.</p>\n"
    );
}

#[test]
fn text_from_the_api_cannot_become_markup() {
    let html = section_list(&[section("x", "<img src=1 onerror=alert(1)>", false)]);
    assert!(!html.contains("<img"));
    assert!(html.contains("&lt;img"));
}

fn topic(id: &str, title: &str) -> Topic {
    Topic {
        id: id.to_owned(),
        section_slug: "general".to_owned(),
        title: title.to_owned(),
        author_username: "alice".to_owned(),
        created_at: "2024-06-07T10:11:12Z".to_owned(),
        tags: vec!["rust".to_owned()],
        sticky: false,
        resolved: false,
        deleted: false,
        pending: false,
        draft: false,
        postscore: 0,
    }
}

fn paged(items: Vec<Topic>, total: u64) -> Paged<Topic> {
    Paged {
        items,
        page: PageInfo {
            number: 1,
            size: 25,
            total,
            total_pages: if total > 25 { 2 } else { 1 },
            has_next: total > 25,
            has_previous: false,
        },
    }
}

#[test]
fn a_topic_list_offers_every_subject_by_title() {
    let html = topic_list(
        &section("general", "General Talk", true),
        &paged(vec![topic("1", "First subject"), topic("2", "Second")], 2),
    );
    assert!(html.contains("<h2>General Talk</h2>"));
    assert!(html.contains("href=\"/topics/1\""));
    assert!(html.contains("First subject"));
    assert!(html.contains("href=\"/topics/2\""));
    assert!(html.contains("<caption>2 subjects</caption>"));
    assert!(html.contains(">alice<"));
    assert!(html.contains("datetime=\"2024-06-07T10:11:12Z\""));
    assert!(html.contains(">2024-06-07 10:11<"));
    assert!(html.contains("href=\"/tags/rust\""));
}

#[test]
fn a_topic_list_with_nothing_in_it_says_so() {
    let html = topic_list(&section("general", "General Talk", true), &paged(vec![], 0));
    assert!(html.contains("No subjects here yet."));
    assert!(html.contains("<caption>0 subjects</caption>"));
}

#[test]
fn one_subject_is_counted_in_the_singular() {
    let html = topic_list(&section("general", "General", true), &paged(vec![], 1));
    assert!(html.contains("<caption>1 subject</caption>"));
}

#[test]
fn what_a_subject_is_carries_as_a_mark() {
    let mut pinned = topic("1", "Pinned");
    pinned.sticky = true;
    pinned.resolved = true;
    let html = topic_list(
        &section("general", "General", true),
        &paged(vec![pinned], 1),
    );
    assert!(
        html.contains("<span class=\"mark\">pinned</span> <span class=\"mark\">resolved</span>")
    );
    let plain = topic_list(
        &section("general", "General", true),
        &paged(vec![topic("2", "Plain")], 1),
    );
    assert!(!plain.contains("class=\"marks\""));
}

#[test]
fn a_subject_with_no_tags_says_so() {
    let mut bare = topic("1", "Bare");
    bare.tags.clear();
    let html = topic_list(&section("general", "General", true), &paged(vec![bare], 1));
    assert!(html.contains(">none<"));
}

#[test]
fn text_from_the_api_cannot_become_markup_in_a_topic_list() {
    let html = topic_list(
        &section("general", "General", true),
        &paged(vec![topic("1", "<b>bold</b>\"x'")], 1),
    );
    assert!(!html.contains("<b>bold</b>"));
    assert!(html.contains("&lt;b&gt;bold&lt;/b&gt;"));
}

#[test]
fn a_pager_offers_the_neighbouring_pages_only() {
    let mut page = paged(vec![], 60).page;
    page.number = 2;
    page.has_previous = true;
    page.has_next = true;
    let html = pager("/sections/general", &page);
    assert!(html.contains("<p>Page 2 of 2</p>"));
    assert!(html.contains("href=\"/sections/general?page=1\""));
    assert!(html.contains("rel=\"prev\""));
    assert!(html.contains("href=\"/sections/general?page=3\""));
    assert!(html.contains("rel=\"next\""));
}

#[test]
fn the_first_page_offers_no_step_back() {
    let html = pager("/sections/general", &paged(vec![], 0).page);
    assert!(html.contains("<p>Page 1 of 1</p>"));
    assert!(!html.contains("rel=\"prev\""));
    assert!(!html.contains("rel=\"next\""));
}

#[test]
fn a_stamp_becomes_a_day_and_a_clock_and_anything_else_is_left_alone() {
    assert_eq!(shown_date("2024-06-07T10:11:12Z"), "2024-06-07 10:11");
    assert_eq!(shown_date("later"), "later");
    assert_eq!(shown_date(""), "");
    assert_eq!(shown_date("2024-06-07"), "2024-06-07");
}

#[test]
fn a_topic_list_page_carries_no_scripting() {
    let html = page(
        &chrome(Theme::Light),
        "General Talk",
        &topic_list(
            &section("general", "General Talk", true),
            &paged(vec![topic("1", "First")], 1),
        ),
    );
    assert!(scripting_free(&html), "not scripting free: {html}");
}

#[test]
fn the_theme_picker_offers_every_theme_and_remembers_the_current_one() {
    let html = theme_picker(Theme::Dark, "/sections/general", "token-value");
    assert!(html.contains("name=\"token\""));
    for theme in Theme::ALL {
        assert!(html.contains(&format!("value=\"{}\"", theme.name())));
    }
    assert!(html.contains("value=\"dark\" selected"));
    assert!(html.contains("value=\"/sections/general\""));
    assert!(html.contains("method=\"post\" action=\"/theme\""));
}

#[test]
fn a_message_page_names_its_heading_and_its_detail() {
    let html = message(
        &chrome(Theme::Light),
        "Unavailable",
        "The board is not answering",
    );
    assert!(html.contains("<h2>Unavailable</h2>"));
    assert!(html.contains("The board is not answering"));
}

#[test]
fn rendered_pages_carry_no_scripting() {
    let pages = [
        page(
            &chrome(Theme::Light),
            "Sections",
            &section_list(&[section("general", "General", true)]),
        ),
        message(&chrome(Theme::Dark), "Unavailable", "try again"),
    ];
    for html in pages {
        assert!(scripting_free(&html), "not scripting free: {html}");
    }
}

fn subject(title: &str, body: &str) -> Subject {
    Subject {
        id: "11111111-1111-1111-1111-111111111111".to_owned(),
        section_slug: "general".to_owned(),
        group_slug: None,
        title: title.to_owned(),
        body: body.to_owned(),
        tags: vec!["rust".to_owned()],
        author_username: "alice".to_owned(),
        created_at: "2024-06-07T10:11:12Z".to_owned(),
        deleted: false,
        deleted_reason: None,
        edited: false,
        postscore: 0,
        pending: false,
        draft: false,
        sticky: false,
        off_front: false,
        resolved: false,
        minor: false,
        open_reports: 0,
    }
}

fn remark(id: &str, author: &str, body: &str) -> Comment {
    Comment {
        id: id.to_owned(),
        topic_id: "11111111-1111-1111-1111-111111111111".to_owned(),
        parent_id: None,
        body: body.to_owned(),
        author_username: author.to_owned(),
        created_at: "2024-06-07T11:00:00Z".to_owned(),
        deleted: false,
        deleted_reason: None,
        edited: false,
        ignored: false,
    }
}

fn held() -> SubjectView {
    SubjectView {
        holding: true,
        ..SubjectView::default()
    }
}

fn remarks(items: Vec<Comment>, total: u64) -> Paged<Comment> {
    Paged {
        items,
        page: PageInfo {
            number: 1,
            size: 25,
            total,
            total_pages: 1,
            has_next: false,
            has_previous: false,
        },
    }
}

#[test]
fn a_subject_page_shows_the_remark_and_the_remarks_under_it() {
    let html = subject_page(
        &subject("First subject", "The opening remark"),
        &remarks(
            vec![
                remark("1", "bob", "A reply"),
                remark("2", "carol", "Another"),
            ],
            2,
        ),
        &held(),
    );
    assert!(html.contains("<h2>First subject</h2>"));
    assert!(html.contains(">alice<"));
    assert!(html.contains("datetime=\"2024-06-07T10:11:12Z\""));
    assert!(html.contains("The opening remark"));
    assert!(html.contains("href=\"/sections/general\""));
    assert!(html.contains("<h3>2 remarks</h3>"));
    assert!(html.contains("id=\"remark-1\""));
    assert!(html.contains(">bob<"));
    assert!(html.contains("A reply"));
    assert!(html.contains(">carol<"));
    assert!(html.contains("Another"));
}

#[test]
fn one_remark_is_counted_in_the_singular() {
    let html = subject_page(
        &subject("First", "body"),
        &remarks(vec![remark("1", "bob", "x")], 1),
        &held(),
    );
    assert!(html.contains("<h3>1 remark</h3>"));
}

#[test]
fn a_subject_with_no_remarks_says_so() {
    let html = subject_page(&subject("First", "body"), &remarks(vec![], 0), &held());
    assert!(html.contains("<p class=\"none\">No remarks here yet.</p>"));
    assert!(html.contains("<h3>0 remarks</h3>"));
}

#[test]
fn what_a_subject_and_a_remark_are_carries_as_a_mark() {
    let mut pinned = subject("First", "body");
    pinned.sticky = true;
    pinned.edited = true;
    let html = subject_page(&pinned, &remarks(vec![], 0), &held());
    assert!(html.contains("<span class=\"mark\">pinned</span> <span class=\"mark\">edited</span>"));
    let mut edited = remark("1", "bob", "x");
    edited.edited = true;
    assert!(
        subject_page(
            &subject("First", "body"),
            &remarks(vec![edited], 1),
            &held()
        )
        .contains("<span class=\"mark\">edited</span>")
    );
}

#[test]
fn a_removed_remark_says_why_and_a_kept_one_says_so() {
    let mut removed = remark("1", "bob", "gone");
    removed.deleted = true;
    removed.deleted_reason = Some("off topic".to_owned());
    let mut kept = remark("2", "carol", "hidden");
    kept.ignored = true;
    let html = subject_page(
        &subject("First", "body"),
        &remarks(vec![removed, kept], 2),
        &held(),
    );
    assert!(html.contains("Removed: off topic"));
    assert!(!html.contains(">gone<"));
    assert!(html.contains("Kept from you."));
    assert!(!html.contains(">hidden<"));
}

#[test]
fn text_from_the_api_cannot_become_markup_in_a_subject_page() {
    let html = subject_page(
        &subject("<b>bold</b>", "<img src=1 onerror=alert(1)>"),
        &remarks(vec![remark("1", "<i>bob", "<script>go()</script>")], 1),
        &held(),
    );
    assert!(!html.contains("<b>"));
    assert!(!html.contains("<img"));
    assert!(!html.contains("<script"));
    assert!(html.contains("&lt;b&gt;bold&lt;/b&gt;"));
    assert!(html.contains("&lt;script&gt;"));
}

#[test]
fn a_subject_written_in_markup_is_rendered() {
    let html = subject_page(
        &subject("First", "One.\n\nTwo *soft* lines"),
        &remarks(vec![], 0),
        &held(),
    );
    assert!(html.contains("<p>One.</p>"), "no paragraph: {html}");
    assert!(
        html.contains("<p>Two <em>soft</em> lines</p>"),
        "markup was not rendered: {html}"
    );
    assert!(!html.contains("*soft*"), "the source was left in: {html}");
}

#[test]
fn a_remark_written_in_markup_is_rendered() {
    let html = subject_page(
        &subject("First", "body"),
        &remarks(vec![remark("1", "bob", "> spoken\n\n- one")], 1),
        &held(),
    );
    assert!(html.contains("<blockquote>"), "no quote: {html}");
    assert!(html.contains("<li>one</li>"), "no item: {html}");
    assert!(!html.contains("> spoken"), "the source was left in: {html}");
}

#[test]
fn a_removed_remark_keeps_its_reason_as_text() {
    let mut removed = remark("1", "bob", "gone");
    removed.deleted = true;
    removed.deleted_reason = Some("*why*".to_owned());
    let html = subject_page(
        &subject("First", "body"),
        &remarks(vec![removed], 1),
        &held(),
    );
    assert!(html.contains("Removed: *why*"), "the reason: {html}");
    assert!(!html.contains("<em>"));
}

#[test]
fn a_subject_page_written_in_markup_carries_no_scripting() {
    let sources = [
        "<script>alert(1)</script>",
        "[go](javascript:alert(1))",
        "> <iframe src=\"/a\"></iframe>",
        "**<b onclick=\"go()\">x</b>**",
        "```\n<script>go()</script>\n```",
    ];
    for source in sources {
        let html = page(
            &chrome(Theme::Light),
            "First subject",
            &subject_page(
                &subject("First", source),
                &remarks(vec![remark("1", "bob", source)], 1),
                &held(),
            ),
        );
        assert!(
            scripting_free(&html),
            "not scripting free: {source} -> {html}"
        );
    }
}

#[test]
fn a_reply_quotes_the_remark_it_answers() {
    let mut answer = remark("2", "carol", "I agree");
    answer.parent_id = Some("1".to_owned());
    let html = comment_list(&[remark("1", "bob", "First thought"), answer], &held());
    assert!(html.contains("class=\"answer\""), "no quote: {html}");
    assert!(
        html.contains("<a href=\"#remark-1\">bob wrote</a>: First thought"),
        "the writer and the words are missing: {html}"
    );
}

#[test]
fn a_remark_that_answers_nothing_carries_no_quote() {
    let html = comment_list(&[remark("1", "bob", "First thought")], &held());
    assert!(!html.contains("class=\"answer\""), "a quote: {html}");
}

#[test]
fn a_reply_to_a_remark_off_the_page_carries_no_quote() {
    let mut answer = remark("2", "carol", "I agree");
    answer.parent_id = Some("9".to_owned());
    let html = comment_list(&[remark("1", "bob", "First thought"), answer], &held());
    assert!(!html.contains("class=\"answer\""), "a quote: {html}");
    assert!(html.contains("I agree"), "the reply is missing: {html}");
}

#[test]
fn a_quote_of_a_remark_that_was_taken_away_says_so() {
    let mut gone = remark("1", "bob", "First thought");
    gone.deleted = true;
    gone.deleted_reason = Some("off topic".to_owned());
    let mut answer = remark("2", "carol", "I agree");
    answer.parent_id = Some("1".to_owned());
    let html = comment_list(&[gone, answer], &held());
    assert!(
        html.contains("Removed: off topic"),
        "the reason is missing: {html}"
    );
    assert!(!html.contains("First thought"), "the text leaked: {html}");
}

#[test]
fn a_long_remark_is_quoted_only_in_part() {
    let long = "x".repeat(400);
    let mut answer = remark("2", "carol", "I agree");
    answer.parent_id = Some("1".to_owned());
    let html = comment_list(&[remark("1", "bob", &long), answer], &held());
    let quote = html.split("class=\"answer\"").nth(1).unwrap_or_default();
    assert!(
        quote.contains(&format!("{}...", "x".repeat(120))),
        "not cut at 120: {quote}"
    );
    assert!(
        !quote.contains(&"x".repeat(121)),
        "the cut came too late: {quote}"
    );
    assert!(html.contains(&long), "the remark itself was cut: {html}");
}

#[test]
fn an_account_named_in_a_remark_is_a_link() {
    let html = comment_list(&[remark("1", "bob", "ask @alice")], &held());
    assert!(
        html.contains("<a class=\"mention\" href=\"/u/alice\">@alice</a>"),
        "no link: {html}"
    );
}

#[test]
fn a_reply_is_set_under_the_remark_it_answers_however_deep() {
    let mut answer = remark("2", "carol", "An answer");
    answer.parent_id = Some("1".to_owned());
    let mut deeper = remark("3", "dave", "Deeper still");
    deeper.parent_id = Some("2".to_owned());
    let html = comment_list(&[remark("1", "bob", "A reply"), answer, deeper], &held());
    let opened = html.matches("<ol").count();
    let closed = html.matches("</ol>").count();
    assert_eq!(
        opened, 3,
        "one list for the top and one per nesting: {html}"
    );
    assert_eq!(closed, 3, "every list is closed: {html}");
    let first = html.find("id=\"remark-1\"").unwrap();
    let second = html.find("id=\"remark-2\"").unwrap();
    let third = html.find("id=\"remark-3\"").unwrap();
    assert!(first < second);
    assert!(second < third);
    assert!(
        html[first..second].contains("<ol>"),
        "the answer opens a list inside its remark: {html}"
    );
    assert!(html[second..third].contains("<ol>"));
}

#[test]
fn a_reply_comes_after_the_remark_it_answers_whatever_order_they_arrive_in() {
    let mut answer = remark("2", "carol", "An answer");
    answer.parent_id = Some("1".to_owned());
    let html = comment_list(&[answer, remark("1", "bob", "A reply")], &held());
    assert!(html.find("id=\"remark-1\"").unwrap() < html.find("id=\"remark-2\"").unwrap());
}

#[test]
fn a_reply_whose_remark_is_not_on_this_page_is_still_shown() {
    let mut orphan = remark("2", "carol", "An answer");
    orphan.parent_id = Some("gone".to_owned());
    let html = comment_list(&[orphan], &held());
    assert!(html.contains("id=\"remark-2\""));
    assert!(html.contains("An answer"));
}

#[test]
fn a_search_page_offers_the_words_it_was_given_and_every_narrowing() {
    let criteria = Criteria::new("adapters", Scope::Comments, Order::Oldest);
    let html = search_page(&criteria, None);
    assert!(html.contains("value=\"adapters\""), "{html}");
    assert!(html.contains("<option value=\"comments\" selected>Remarks</option>"));
    assert!(html.contains("<option value=\"oldest\" selected>Oldest first</option>"));
    assert!(html.contains("<option value=\"newest\">Newest first</option>"));
    assert!(html.contains("<option value=\"everything\">Everything</option>"));
    assert!(!html.contains("hits"));
}

#[test]
fn a_search_page_keeps_the_words_of_a_hit_as_words() {
    let criteria = Criteria::new("<script>x</script>", Scope::Everything, Order::Relevance);
    let html = search_page(
        &criteria,
        Some(&[
            Hit::Topic(hit_topic("11", "<b>Ports</b>", "alice")),
            Hit::Comment(hit_comment(
                "33",
                "11",
                "Adapters keep the <i>domain</i> clean",
            )),
        ]),
    );
    assert!(scripting_free(&html), "not scripting free: {html}");
    assert!(html.contains("&lt;script&gt;"), "{html}");
    assert!(html.contains("&lt;b&gt;Ports&lt;/b&gt;"), "{html}");
    assert!(html.contains("<h3>2 hits</h3>"), "{html}");
    assert!(html.contains("<li class=\"hit hit-topic\">"), "{html}");
    assert!(html.contains("<li class=\"hit hit-comment\">"), "{html}");
    assert!(html.contains("href=\"/topics/11#remark-33\""), "{html}");
}

#[test]
fn a_remark_hit_shows_the_first_words_of_the_remark() {
    let criteria = Criteria::new("adapters", Scope::Comments, Order::Relevance);
    let long: String = "word ".repeat(200);
    let html = search_page(
        &criteria,
        Some(&[Hit::Comment(hit_comment("33", "11", &long))]),
    );
    assert!(html.contains("<h3>1 hit</h3>"), "{html}");
    assert!(html.contains("..."), "{html}");
    assert!(!html.contains(&long), "a long remark is cut short");
}

#[test]
fn a_search_without_words_offers_no_narrowing() {
    let criteria = Criteria::new("", Scope::Everything, Order::Relevance);
    assert!(!search_page(&criteria, None).contains("Narrow to:"));
    assert!(search_page(&criteria, Some(&[])).contains("Narrow to:"));
}

#[test]
fn a_search_that_found_nothing_says_so() {
    let criteria = Criteria::new("nothing", Scope::Everything, Order::Relevance);
    let html = search_page(&criteria, Some(&[]));
    assert!(html.contains("<h3>0 hits</h3>"), "{html}");
    assert!(
        html.contains("Nothing was written for those words."),
        "{html}"
    );
}

#[test]
fn a_subject_page_carries_no_scripting() {
    let html = page(
        &chrome(Theme::Light),
        "First subject",
        &subject_page(
            &subject("First", "body"),
            &remarks(vec![remark("1", "bob", "A reply")], 1),
            &held(),
        ),
    );
    assert!(scripting_free(&html), "not scripting free: {html}");
}

#[test]
fn scripting_is_recognised_wherever_it_hides() {
    assert!(!scripting_free("<p onclick=\"go()\">x</p>"));
    assert!(!scripting_free("<script src=\"/a.js\"></script>"));
    assert!(!scripting_free("<a href=\"javascript:go()\">x</a>"));
    assert!(!scripting_free("<noscript>turn it on</noscript>"));
    assert!(!scripting_free("<iframe src=\"/a\"></iframe>"));
    assert!(scripting_free("<p>on click = nothing happens</p>"));
    assert!(scripting_free("<p class=\"online\">online</p>"));
    assert!(scripting_free("<p>&lt;img src=1 onerror=go()&gt;</p>"));
    assert!(!scripting_free("<a href=\"javascript:go()\">x</a>"));
    assert!(scripting_free("<p>the words javascript: on a page</p>"));
}
fn one_page(total: u64) -> PageInfo {
    PageInfo {
        number: 1,
        size: 25,
        total,
        total_pages: 1,
        has_next: false,
        has_previous: false,
    }
}

fn report(id: &str, remark: Option<&str>) -> ReportView {
    ReportView {
        id: id.to_owned(),
        topic_id: "11111111-1111-1111-1111-111111111111".to_owned(),
        comment_id: remark.map(|remark| remark.to_owned()),
        reporter: "bob".to_owned(),
        kind: "rule".to_owned(),
        reason: "spam".to_owned(),
        created_at: "2024-12-18T01:00:00Z".to_owned(),
    }
}

#[test]
fn a_subject_carries_the_way_to_report_it() {
    let page = subject_page(
        &subject("First", "body"),
        &remarks(vec![remark("1", "bob", "A reply")], 1),
        &held(),
    );
    assert!(
        page.contains("action=\"/topics/11111111-1111-1111-1111-111111111111/report\""),
        "{page}"
    );
    assert!(page.contains("name=\"kind\""), "{page}");
    assert!(page.contains("name=\"reason\""), "{page}");
}

#[test]
fn a_remark_carries_the_way_to_report_it() {
    let page = comment_list(&[remark("1", "bob", "A reply")], &held());
    assert!(
        page.contains("action=\"/topics/11111111-1111-1111-1111-111111111111/comments/1/report\""),
        "{page}"
    );
}

#[test]
fn one_with_no_account_is_offered_no_way_to_report() {
    let page = subject_page(
        &subject("First", "body"),
        &remarks(vec![remark("1", "bob", "A reply")], 1),
        &SubjectView::default(),
    );
    assert!(!page.contains("/report"), "{page}");
}

#[test]
fn the_open_reports_are_on_a_page_of_their_own() {
    let page = reports_page(&chrome(Theme::Light), &[report("1", None)], &one_page(1));
    assert!(page.contains("<h2>Open reports</h2>"), "{page}");
    assert!(page.contains(">bob<"), "{page}");
    assert!(page.contains("rule"), "{page}");
    assert!(page.contains("spam"), "{page}");
    assert!(
        page.contains("href=\"/topics/11111111-1111-1111-1111-111111111111\""),
        "{page}"
    );
    assert!(page.contains("action=\"/reports/1/close\""), "{page}");
}

#[test]
fn a_report_of_a_remark_points_at_the_remark() {
    let page = reports_page(
        &chrome(Theme::Light),
        &[report("1", Some("7"))],
        &one_page(1),
    );
    assert!(
        page.contains("href=\"/topics/11111111-1111-1111-1111-111111111111#remark-7\""),
        "{page}"
    );
}

#[test]
fn a_board_with_no_open_reports_says_so() {
    let page = reports_page(&chrome(Theme::Light), &[], &one_page(0));
    assert!(page.contains("No open reports"), "{page}");
}

#[test]
fn a_reports_page_carries_no_scripting() {
    let page = page(
        &chrome(Theme::Light),
        "Open reports",
        &reports_page(
            &chrome(Theme::Light),
            &[ReportView {
                id: "1".to_owned(),
                topic_id: "2".to_owned(),
                comment_id: None,
                reporter: "<script>".to_owned(),
                kind: "rule".to_owned(),
                reason: "<img src=1 onerror=go()>".to_owned(),
                created_at: "2024-12-18T01:00:00Z".to_owned(),
            }],
            &one_page(1),
        ),
    );
    assert!(scripting_free(&page), "not scripting free: {page}");
}

#[test]
fn the_masthead_groups_the_account_and_the_picker_in_one_toolbar() {
    let page = page(&chrome(Theme::Light), "Title", "<p>x</p>");
    let start = page.find("<div class=\"tools\">").expect("no toolbar");
    let end = start
        + page[start..]
            .find("</div>\n</header>")
            .expect("toolbar unclosed");
    let tools = &page[start..end];
    assert!(tools.contains("class=\"account\""));
    assert!(tools.contains("class=\"theme-picker\""));
    assert!(!page[..start].contains("class=\"account\""));
}

#[test]
fn a_page_has_one_first_level_heading_and_one_navigation() {
    let page = page(&chrome(Theme::Dark), "Title", "<h2>Body</h2>");
    assert_eq!(page.matches("<h1>").count(), 1);
    assert_eq!(page.matches("<nav").count(), 1);
    assert_eq!(page.matches("<main").count(), 1);
}

#[test]
fn a_message_is_a_notice_with_a_way_back() {
    let html = message(&chrome(Theme::Light), "Gone", "It is gone");
    assert!(html.contains("<div class=\"notice\">"));
    assert!(html.contains("<h2>Gone</h2>"));
    assert!(html.contains("href=\"/\""));
}

#[test]
fn every_field_is_a_label_tied_to_its_control() {
    let html = field("email", "Email", "email", "email", "a@b.example");
    assert!(html.contains("<label for=\"email\">"));
    assert!(html.contains("id=\"email\" name=\"email\""));
}

#[test]
fn each_mark_of_a_topic_is_its_own_word() {
    let mut flagged = topic("1", "First");
    flagged.sticky = true;
    flagged.resolved = true;
    let rows = topic_rows(&[flagged]);
    assert!(rows.contains("<span class=\"mark\">pinned</span>"));
    assert!(rows.contains("<span class=\"mark\">resolved</span>"));
    assert!(!rows.contains("(pinned"));
    let plain = topic_rows(&[topic("2", "Second")]);
    assert!(!plain.contains("class=\"mark"));
}

#[test]
fn each_tag_of_a_topic_is_a_link_of_its_own() {
    let mut tagged = topic("1", "First");
    tagged.tags = vec!["rust".to_owned(), "web".to_owned()];
    let rows = topic_rows(&[tagged]);
    assert!(rows.contains("<a class=\"tag\" href=\"/tags/rust\">rust</a>"));
    assert!(rows.contains("<a class=\"tag\" href=\"/tags/web\">web</a>"));
    assert!(!rows.contains("</a>, <a"));
}

#[test]
fn no_sections_is_said_in_the_muted_voice() {
    assert!(section_list(&[]).contains("<p class=\"none\">No sections yet.</p>"));
}

#[test]
fn the_links_under_a_subject_are_separate_links_with_no_bars_between() {
    let html = subject_page(&subject("First", "body"), &remarks(vec![], 0), &held());
    let start = html.find("<p class=\"links\">").expect("no links");
    let end = start + html[start..].find("</p>").unwrap();
    assert!(!html[start..end].contains('|'));
    assert!(html[start..end].matches("<a ").count() >= 3);
}

#[test]
fn the_actions_of_a_subject_and_a_remark_are_separate_links_with_no_bars() {
    let html = subject_page(
        &subject("First", "body"),
        &remarks(vec![remark("1", "bob", "x")], 1),
        &held(),
    );
    for part in html.split("<p class=\"actions\">").skip(1) {
        let line = part.split("</p>").next().unwrap();
        assert!(!line.contains('|'), "a bar between actions: {line}");
    }
}

#[test]
fn the_subject_forms_say_how_tags_are_written() {
    let section = section("general", "General", true);
    let write = subject_form_page(&section, &chrome(Theme::Light), None);
    assert!(write.contains("<span class=\"hint\">Separated by commas</span>"));
    let change = subject_edit_page(&subject("First", "body"), &chrome(Theme::Light), None);
    assert!(change.contains("<span class=\"hint\">Separated by commas</span>"));
}

#[test]
fn the_writing_forms_keep_their_token_labels_and_one_submit() {
    let section = section("general", "General", true);
    let pages = [
        subject_form_page(&section, &chrome(Theme::Light), Some("Too short")),
        remark_form_page(&subject("First", "body"), None, &chrome(Theme::Light), None),
        subject_edit_page(&subject("First", "body"), &chrome(Theme::Light), None),
    ];
    for page in pages {
        assert!(page.contains("name=\"token\" value=\"token-value\""));
        assert_eq!(page.matches("type=\"submit\"").count(), 1);
        for control in page.split("<textarea id=\"").skip(1) {
            let id = control.split('"').next().unwrap();
            assert!(page.contains(&format!("<label for=\"{id}\">")));
        }
    }
}

#[test]
fn the_other_way_in_is_a_link_of_its_own() {
    let register = register_page(&chrome(Theme::Light), None);
    assert!(register.contains("<p class=\"links\"><a href=\"/sign-in\">"));
    let sign_in = sign_in_page(&chrome(Theme::Light), None);
    assert!(sign_in.contains("<p class=\"links\"><a href=\"/register\">"));
}

#[test]
fn the_invitation_field_says_when_it_is_wanted() {
    let register = register_page(&chrome(Theme::Light), None);
    assert!(register.contains("<span class=\"hint\">Only if you were given one</span>"));
}

fn notification(read: bool) -> Notification {
    Notification {
        id: "n1".to_owned(),
        topic_id: "t1".to_owned(),
        topic_title: "First".to_owned(),
        comment_id: "c1".to_owned(),
        actor_username: "bob".to_owned(),
        created_at: "2024-06-07T10:11:12Z".to_owned(),
        read,
        kind: "reply".to_owned(),
    }
}

#[test]
fn an_unread_notification_says_so_in_words() {
    let unread = notice_item(&notification(false), &chrome(Theme::Light));
    assert!(unread.contains("<span class=\"mark\">new</span>"));
    assert!(unread.contains("Mark read"));
    let read = notice_item(&notification(true), &chrome(Theme::Light));
    assert!(!read.contains("class=\"mark\""));
    assert!(!read.contains("Mark read"));
}

#[test]
fn the_reaction_a_reader_gave_says_so_in_a_word() {
    let reactions = Reactions {
        counts: vec![client::ReactionCount {
            kind: "like".to_owned(),
            count: 2,
        }],
        mine: Some("like".to_owned()),
    };
    let bar = reaction_bar(&ReactionView {
        action: "/a".to_owned(),
        clear: "/c".to_owned(),
        counts: Some(&reactions),
        token: "t",
        holding: true,
    });
    assert_eq!(bar.matches("<span class=\"mark\">yours</span>").count(), 1);
    assert!(bar.contains("like 2 <span class=\"mark\">yours</span>"));
}

#[test]
fn the_poll_option_a_reader_voted_for_says_so_in_a_word() {
    let mut view = held();
    view.poll = Some(Poll {
        id: "p".to_owned(),
        topic_id: "t".to_owned(),
        question: "Which?".to_owned(),
        options: vec![
            client::PollOption {
                id: "a".to_owned(),
                text: "First".to_owned(),
                votes: 1,
            },
            client::PollOption {
                id: "b".to_owned(),
                text: "Second".to_owned(),
                votes: 0,
            },
        ],
        mine: Some("a".to_owned()),
        total_votes: 1,
    });
    let html = subject_page(&subject("T", "b"), &remarks(vec![], 0), &view);
    assert_eq!(html.matches("<span class=\"mark\">yours</span>").count(), 1);
    assert!(html.contains("First (1) <span class=\"mark\">yours</span></button>"));
    assert!(html.contains(">Second (0)</button>"));
}

#[test]
fn the_search_choice_in_force_says_so_in_a_word() {
    let html = narrowing(&Criteria::new("x", Scope::Everything, Order::Relevance));
    assert_eq!(
        html.matches("<span class=\"mark\">current</span>").count(),
        2
    );
}

#[test]
fn every_table_sits_in_a_scrolling_wrapper_that_can_be_focused() {
    let list = topic_list(
        &section("general", "General", true),
        &paged(vec![topic("1", "First")], 1),
    );
    let sections = section_list(&[section("x", "X", true)]);
    for html in [list, sections] {
        assert_eq!(
            html.matches("<div class=\"scroll\" tabindex=\"0\">\n<table")
                .count(),
            1
        );
        assert!(html.contains("</table>\n</div>\n"));
    }
}
