mod shared;

use shared::{front, http};
use stub::{Answer, Stub};

const SECTIONS: &str = "[{\"slug\":\"general\",\"title\":\"General Talk\",\"topics_score\":\"anyone\",\"may_post\":true}]";

const THEMES: [&str; 2] = ["dark", "light"];
const REMOVED: [&str; 2] = ["classic", "contrast"];

const PAGES: [&str; 7] = [
    "/",
    "/sign-in",
    "/register",
    "/forgot",
    "/activate",
    "/search",
    "/nowhere",
];

async fn stub() -> String {
    Stub::serve(Answer::fixed("200 OK", "application/json", SECTIONS))
        .await
        .base()
}

#[tokio::test]
async fn a_chosen_theme_is_on_the_html_and_the_body_of_every_page() {
    let base = front(&stub().await).await;
    for theme in THEMES {
        for path in PAGES {
            let page = http()
                .get(format!("{base}{path}"))
                .header("cookie", format!("theme={theme}"))
                .send()
                .await
                .unwrap()
                .text()
                .await
                .unwrap();
            assert!(
                front::html::scripting_free(&page),
                "{path} in {theme} carries scripting"
            );
            assert!(
                !page.contains("<style") && !page.contains(" style=\""),
                "{path} in {theme} carries inline style"
            );
            let html = page
                .lines()
                .find(|line| line.starts_with("<html"))
                .expect("a page opens its html element");
            assert!(
                html.contains(&format!("class=\"theme-{theme}\"")),
                "{path} in {theme} misses the theme on the html"
            );
            assert!(
                html.contains("lang=\"en\""),
                "{path} in {theme} carries no language"
            );
            let body = page
                .lines()
                .find(|line| line.trim_start().starts_with("<body"))
                .expect("a page opens its body element");
            assert!(
                body.contains(&format!("class=\"theme-{theme}\"")),
                "{path} in {theme} misses the theme on the body"
            );
        }
    }
}

#[tokio::test]
async fn a_reader_with_no_choice_keeps_the_light_theme() {
    let base = front(&stub().await).await;
    let page = http()
        .get(&base)
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(
        page.lines()
            .any(|line| line.starts_with("<html") && line.contains("class=\"theme-light\""))
    );
}

#[tokio::test]
async fn the_stylesheet_carries_the_two_themes_and_they_differ() {
    let base = front(&stub().await).await;
    let response = http()
        .get(format!("{base}/static/style.css"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert!(
        response
            .headers()
            .get("content-type")
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("text/css")
    );
    let css = response.text().await.unwrap();
    assert!(
        css.contains("body.theme-dark"),
        "the stylesheet lacks the dark theme"
    );
    for theme in REMOVED {
        assert!(
            !css.contains(&format!("theme-{theme}")),
            "the stylesheet still carries the {theme} theme"
        );
    }
    let mut pages: Vec<String> = css
        .lines()
        .filter_map(|line| line.split("--page:").nth(1))
        .map(|value| value.trim().to_owned())
        .collect();
    pages.sort();
    pages.dedup();
    assert!(pages.len() >= 2, "the themes look alike: {pages:?}");
}

#[tokio::test]
async fn a_theme_choice_without_the_token_of_the_page_is_refused() {
    let base = front(&stub().await).await;
    let response = http()
        .post(format!("{base}/theme"))
        .form(&[("theme", "dark")])
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 403);
    let cookies = response.headers().get_all("set-cookie");
    let theme_set = cookies.iter().any(|value| {
        value
            .to_str()
            .map(|raw| raw.split(';').next().unwrap_or("").starts_with("theme="))
            .unwrap_or(false)
    });
    assert!(!theme_set, "a refused choice changes the theme");
}

#[tokio::test]
async fn a_stored_choice_of_a_removed_theme_renders_the_light_one() {
    let base = front(&stub().await).await;
    for theme in REMOVED {
        let html = http()
            .get(format!("{base}/sign-in"))
            .header("cookie", format!("theme={theme}"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        assert!(
            html.contains("class=\"theme-light\""),
            "{theme} is not light"
        );
        assert!(
            !html.contains(&format!("theme-{theme}")),
            "{theme} survives"
        );
    }
}
