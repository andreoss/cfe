mod shared;

use shared::{front, http};
use stub::{Answer, Reply, Stub};

const FEED: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n",
    "<feed xmlns=\"http://www.w3.org/2005/Atom\">\n",
    "  <title>general</title>\n",
    "</feed>\n"
);

const SECTION: &str = concat!(
    "{\"slug\":\"general\",\"title\":\"General Talk\",",
    "\"topics_score\":\"anyone\",\"may_post\":true}"
);

const SUBJECTS: &str = concat!(
    "{\"items\":[],",
    "\"page\":{\"number\":1,\"size\":20,\"total\":0,\"total_pages\":1,",
    "\"has_next\":false,\"has_previous\":false}}"
);

const TAG: &str = "{\"slug\":\"rust\",\"description\":null,\"means\":null,\"following\":false}";

type Log = stub::SeenLog;

async fn board(with_feed: bool) -> (String, Log) {
    let stub = Stub::serve(Answer::routed(move |path| {
        let (answer, kind, body) = match path {
            "/api/sections" => ("200 OK", "application/json", format!("[{SECTION}]")),
            "/api/sections/general/topics" => ("200 OK", "application/json", SUBJECTS.to_owned()),
            "/api/tags/rust" => ("200 OK", "application/json", TAG.to_owned()),
            "/api/tags/rust/topics" => ("200 OK", "application/json", SUBJECTS.to_owned()),
            other if other.ends_with("/feed") && with_feed => (
                "200 OK",
                "application/atom+xml; charset=utf-8",
                FEED.to_owned(),
            ),
            _ => (
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}".to_owned(),
            ),
        };
        Reply {
            status: answer,
            content_type: kind,
            body,
            extra: Vec::new(),
        }
    }))
    .await;
    (stub.base(), stub.log())
}

async fn page(base: &str, address: &str) -> String {
    http()
        .get(format!("{base}{address}"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap()
}

#[tokio::test]
async fn a_section_offers_the_feed_of_its_subjects() {
    let (board_url, _) = board(true).await;
    let base = front(&board_url).await;
    let page = page(&base, "/sections/general").await;
    assert!(
        page.contains("<a href=\"/sections/general/feed\" type=\"application/atom+xml\">"),
        "{page}"
    );
}

#[tokio::test]
async fn a_tag_offers_the_feed_of_its_subjects() {
    let (board_url, _) = board(true).await;
    let base = front(&board_url).await;
    let page = page(&base, "/tags/rust").await;
    assert!(
        page.contains("<a href=\"/tags/rust/feed\" type=\"application/atom+xml\">"),
        "{page}"
    );
}

#[tokio::test]
async fn the_feed_of_a_section_comes_back_as_a_feed() {
    let (board_url, log) = board(true).await;
    let base = front(&board_url).await;
    let response = http()
        .get(format!("{base}/sections/general/feed"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("application/atom+xml; charset=utf-8")
    );
    let body = response.text().await.unwrap();
    assert!(body.contains("<title>general</title>"), "{body}");
    assert!(
        log.targets()
            .contains(&"/api/sections/general/feed".to_owned()),
        "{:?}",
        log.targets()
    );
}

#[tokio::test]
async fn the_feed_of_a_tag_comes_back_as_a_feed() {
    let (board_url, log) = board(true).await;
    let base = front(&board_url).await;
    let response = http()
        .get(format!("{base}/tags/rust/feed"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("application/atom+xml; charset=utf-8")
    );
    assert!(
        log.targets().contains(&"/api/tags/rust/feed".to_owned()),
        "{:?}",
        log.targets()
    );
}

#[tokio::test]
async fn a_board_without_a_feed_answers_with_nothing_here() {
    let (board_url, _) = board(false).await;
    let base = front(&board_url).await;
    let response = http()
        .get(format!("{base}/tags/rust/feed"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 404);
}

#[tokio::test]
async fn a_feed_is_not_a_page_and_carries_no_scripting() {
    let (board_url, _) = board(true).await;
    let base = front(&board_url).await;
    let body = http()
        .get(format!("{base}/sections/general/feed"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(!body.contains("<!DOCTYPE html>"), "{body}");
    assert!(
        front::html::scripting_free(&body),
        "not scripting free: {body}"
    );
}
