use client::{ApiClient, ClientError};
use stub::{Answer, Stub};

type Log = stub::SeenLog;

async fn board(response: &'static str) -> (String, Log) {
    let stub = Stub::serve(Answer::raw(response)).await;
    (stub.base(), stub.log())
}

fn answer(status: &'static str, headers: &[&'static str], body: &'static str) -> &'static str {
    let mut response = format!("HTTP/1.1 {status}\r\n");
    for header in headers {
        response.push_str(header);
        response.push_str("\r\n");
    }
    response.push_str(&format!("content-length: {}\r\n", body.len()));
    response.push_str("connection: close\r\n\r\n");
    let leaked: &'static mut String = Box::leak(Box::new(response + body));
    leaked
}

const FEED: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n",
    "<feed xmlns=\"http://www.w3.org/2005/Atom\">\n",
    "  <title>general</title>\n",
    "</feed>\n"
);

const ATOM: &[&str] = &["content-type: application/atom+xml; charset=utf-8"];

#[tokio::test]
async fn the_feed_of_a_section_is_asked_for_by_its_address() {
    let (base, log) = board(answer("200 OK", ATOM, FEED)).await;
    let client = ApiClient::new(&base).unwrap();
    client.section_feed("general").await.unwrap();
    let request = log.last();
    assert!(
        request.starts_with("GET /api/sections/general/feed "),
        "{request}"
    );
}

#[tokio::test]
async fn the_feed_of_a_tag_is_asked_for_by_its_address() {
    let (base, log) = board(answer("200 OK", ATOM, FEED)).await;
    let client = ApiClient::new(&base).unwrap();
    client.tag_feed("rust").await.unwrap();
    let request = log.last();
    assert!(request.starts_with("GET /api/tags/rust/feed "), "{request}");
}

#[tokio::test]
async fn a_feed_keeps_the_kind_it_was_given_and_its_words() {
    let (base, _) = board(answer("200 OK", ATOM, FEED)).await;
    let client = ApiClient::new(&base).unwrap();
    let feed = client.section_feed("general").await.unwrap().unwrap();
    assert_eq!(feed.content_type(), "application/atom+xml; charset=utf-8");
    assert!(feed.body().contains("<title>general</title>"));
}

#[tokio::test]
async fn a_feed_the_board_does_not_have_answers_with_nothing() {
    let (base, _) = board(answer(
        "404 Not Found",
        &["content-type: application/json"],
        "{\"error\":\"not found\"}",
    ))
    .await;
    let client = ApiClient::new(&base).unwrap();
    assert!(client.tag_feed("rust").await.unwrap().is_none());
}

#[tokio::test]
async fn a_feed_the_board_refuses_keeps_its_reason() {
    let (base, _) = board(answer(
        "422 Unprocessable Entity",
        &["content-type: application/json"],
        "{\"error\":\"invalid tag\"}",
    ))
    .await;
    let client = ApiClient::new(&base).unwrap();
    match client.tag_feed("rust!").await {
        Err(ClientError::Rejected { status, reason }) => {
            assert_eq!(status, 422);
            assert_eq!(reason, "invalid tag");
        }
        other => panic!("a refused feed must keep its reason: {other:?}"),
    }
}
