mod shared;

use front::config::Config;
use front::routes;
use shared::{front, http};
use stub::{Answer, Reply, Stub};

const SECTIONS: &str =
    "[{\"slug\":\"general\",\"title\":\"General\",\"topics_score\":\"0\",\"may_post\":true}]";

const SUBJECT: &str = concat!(
    "{\"id\":\"11111111-1111-1111-1111-111111111111\",",
    "\"section_slug\":\"general\",\"group_slug\":null,",
    "\"title\":\"Ports and adapters\",\"body\":\"the body of it\",",
    "\"tags\":[\"rust\"],\"author_username\":\"anonymous\",",
    "\"created_at\":\"2024-06-07T10:11:12Z\",\"deleted\":false,",
    "\"deleted_reason\":null,\"edited\":false,\"postscore\":0,",
    "\"pending\":false,\"draft\":false,\"sticky\":false,",
    "\"off_front\":false,\"resolved\":false,\"minor\":false,",
    "\"open_reports\":0}"
);

const REMARK: &str = concat!(
    "{\"id\":\"33333333-3333-3333-3333-333333333333\",",
    "\"topic_id\":\"11111111-1111-1111-1111-111111111111\",",
    "\"parent_id\":null,\"body\":\"a remark on it\",",
    "\"author_username\":\"anonymous\",",
    "\"created_at\":\"2024-06-07T11:12:13Z\",\"deleted\":false,",
    "\"deleted_reason\":null,\"edited\":false,\"ignored\":false}"
);

const REMARKS: &str = concat!(
    "{\"items\":[],\"page\":{\"number\":1,\"size\":20,\"total\":0,",
    "\"total_pages\":1,\"has_next\":false,\"has_previous\":false}}"
);

const SUBJECT_ID: &str = "11111111-1111-1111-1111-111111111111";

type Log = stub::SeenLog;

async fn board() -> (String, Log) {
    let stub = Stub::serve(Answer::routed(move |path| {
        let (status, body): (&str, &str) = match path {
            "/api/me" => ("200 OK", "null"),
            "/api/sections" => ("200 OK", SECTIONS),
            "/api/sections/general/topics" => ("201 Created", SUBJECT),
            "/api/topics/11111111-1111-1111-1111-111111111111" => ("200 OK", SUBJECT),
            "/api/topics/11111111-1111-1111-1111-111111111111/comments" => ("200 OK", REMARKS),
            _ => ("200 OK", "[]"),
        };
        Reply {
            status,
            content_type: "application/json",
            body: body.to_owned(),
            extra: Vec::new(),
        }
    }))
    .await;
    (stub.base(), stub.log())
}

async fn remarking_board() -> (String, Log) {
    let stub = Stub::serve(Answer::method_routed(move |method, path| {
        let (status, body): (&str, &str) = match path {
            "/api/me" => ("200 OK", "null"),
            "/api/topics/11111111-1111-1111-1111-111111111111" => ("200 OK", SUBJECT),
            "/api/topics/11111111-1111-1111-1111-111111111111/comments" => match method {
                "POST" => ("201 Created", REMARK),
                _ => ("200 OK", REMARKS),
            },
            _ => ("200 OK", "[]"),
        };
        Reply {
            status,
            content_type: "application/json",
            body: body.to_owned(),
            extra: Vec::new(),
        }
    }))
    .await;
    (stub.base(), stub.log())
}

async fn welcoming_front(server_url: &str) -> String {
    let mut vars = std::collections::BTreeMap::new();
    vars.insert(front::config::SERVER_URL.to_owned(), server_url.to_owned());
    vars.insert(front::config::ANONYMOUS_ENABLE.to_owned(), "1".to_owned());
    let config = Config::from_vars(&vars);
    let app = front::App::new(&config).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, routes::router(app)).await;
    });
    format!("http://{address}")
}

async fn token_of(base: &str) -> String {
    let response = http().get(base).send().await.unwrap();
    let token = response
        .headers()
        .get("set-cookie")
        .and_then(|value| value.to_str().ok())
        .and_then(|raw| raw.split(';').next())
        .and_then(|pair| pair.strip_prefix("token="))
        .expect("a page answers with a token")
        .to_owned();
    response.text().await.unwrap();
    token
}

#[tokio::test]
async fn the_write_form_sends_a_stranger_to_sign_in_when_nobody_welcomes_them() {
    let (board_url, _) = board().await;
    let base = front(&board_url).await;
    let response = http()
        .get(format!("{base}/sections/general/post"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 303);
    assert!(
        response
            .headers()
            .get("location")
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("/sign-in"),
        "a stranger is sent to sign in"
    );
}

#[tokio::test]
async fn the_write_form_opens_for_a_stranger_who_is_welcome() {
    let (board_url, _) = board().await;
    let base = welcoming_front(&board_url).await;
    let page = http()
        .get(format!("{base}/sections/general/post"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(page.contains("<h2>Write a subject</h2>"), "{page}");
    assert!(front::html::scripting_free(&page), "scripting: {page}");
}

#[tokio::test]
async fn a_subject_written_by_a_welcome_stranger_is_carried_to_the_board() {
    let (board_url, log) = board().await;
    let base = welcoming_front(&board_url).await;
    let token = token_of(&base).await;
    let response = http()
        .post(format!("{base}/sections/general/post"))
        .header("cookie", format!("token={token}"))
        .form(&[
            ("token", token.as_str()),
            ("title", "A title for it"),
            ("body", "the body of it"),
        ])
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 303);
    assert_eq!(
        response
            .headers()
            .get("location")
            .unwrap()
            .to_str()
            .unwrap(),
        format!("/topics/{SUBJECT_ID}")
    );
    assert!(
        log.targets()
            .iter()
            .any(|target| target == "/api/sections/general/topics"),
        "{:?}",
        log.targets()
    );
}

#[tokio::test]
async fn a_subject_written_by_an_unwelcome_stranger_is_not_carried_to_the_board() {
    let (board_url, log) = board().await;
    let base = front(&board_url).await;
    let token = token_of(&base).await;
    let response = http()
        .post(format!("{base}/sections/general/post"))
        .header("cookie", format!("token={token}"))
        .form(&[
            ("token", token.as_str()),
            ("title", "A title for it"),
            ("body", "the body of it"),
        ])
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 303);
    assert!(
        !log.targets()
            .iter()
            .any(|target| target == "/api/sections/general/topics"),
        "{:?}",
        log.targets()
    );
}

#[tokio::test]
async fn the_reply_form_opens_for_a_stranger_who_is_welcome() {
    let (board_url, _) = remarking_board().await;
    let base = welcoming_front(&board_url).await;
    let page = http()
        .get(format!("{base}/topics/{SUBJECT_ID}/reply"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(page.contains("name=\"body\""), "{page}");
    assert!(front::html::scripting_free(&page), "scripting: {page}");
}

#[tokio::test]
async fn a_remark_written_by_a_welcome_stranger_is_carried_to_the_board() {
    let (board_url, log) = remarking_board().await;
    let base = welcoming_front(&board_url).await;
    let token = token_of(&base).await;
    let response = http()
        .post(format!("{base}/topics/{SUBJECT_ID}/comments"))
        .header("cookie", format!("token={token}"))
        .form(&[("token", token.as_str()), ("body", "a remark on it")])
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 303);
    assert!(
        log.targets()
            .iter()
            .any(|target| target.as_str() == format!("/api/topics/{SUBJECT_ID}/comments")),
        "{:?}",
        log.targets()
    );
}

#[tokio::test]
async fn a_welcome_stranger_is_offered_the_way_to_answer() {
    let (board_url, _) = remarking_board().await;
    let base = welcoming_front(&board_url).await;
    let page = http()
        .get(format!("{base}/topics/{SUBJECT_ID}"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(page.contains(">Answer</a>"), "{page}");
    assert!(!page.contains(">Change</a>"), "{page}");
    assert!(!page.contains(">Remove</a>"), "{page}");
}

#[tokio::test]
async fn an_unwelcome_stranger_is_offered_nothing_to_do() {
    let (board_url, _) = remarking_board().await;
    let base = front(&board_url).await;
    let page = http()
        .get(format!("{base}/topics/{SUBJECT_ID}"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(!page.contains(">Answer</a>"), "{page}");
}
