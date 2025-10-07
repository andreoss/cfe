mod shared;

use shared::{front, http};
use stub::{Answer, Reply, Stub};

const SECTIONS: &str = "[]";
const ACCOUNT: &str = "{\"id\":\"7f2c\",\"username\":\"alice\",\"role\":\"user\"}";

type Log = stub::SeenLog;

async fn board(mode: &'static str) -> (String, Log) {
    let stub = Stub::serve(Answer::routed(move |path| {
        let (status, body, extra): (&str, &str, Vec<&str>) = match path {
            "/api/register" | "/api/sign-in" if mode == "taken" => {
                ("409 Conflict", "{\"error\":\"username taken\"}", Vec::new())
            }
            "/api/register" | "/api/sign-in" => (
                "200 OK",
                ACCOUNT,
                vec!["set-cookie: session=tok9; Path=/; HttpOnly; SameSite=Strict"],
            ),
            "/api/sign-out" => (
                "200 OK",
                "",
                vec!["set-cookie: session=; Path=/; Max-Age=0; HttpOnly"],
            ),
            "/api/me" => ("200 OK", ACCOUNT, Vec::new()),
            _ => ("200 OK", SECTIONS, Vec::new()),
        };
        Reply {
            status,
            content_type: "application/json",
            body: body.to_owned(),
            extra,
        }
    }))
    .await;
    (stub.base(), stub.log())
}

async fn token_of(base: &str) -> (String, String) {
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
    (format!("token={token}"), token)
}

#[tokio::test]
async fn the_register_page_is_a_form_with_a_token() {
    let (board_url, _) = board("ok").await;
    let base = front(&board_url).await;
    let page = http()
        .get(format!("{base}/register"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(page.contains("<h2>Register</h2>"), "{page}");
    assert!(page.contains("method=\"post\" action=\"/register\""));
    assert!(page.contains("id=\"username\" name=\"username\" type=\"text\""));
    assert!(page.contains("id=\"email\" name=\"email\" type=\"email\""));
    assert!(page.contains("id=\"password\" name=\"password\" type=\"password\""));
    assert!(page.contains("type=\"hidden\" name=\"token\""));
    assert!(front::html::scripting_free(&page), "scripting: {page}");
}

#[tokio::test]
async fn a_registration_sets_the_session_cookie() {
    let (board_url, log) = board("ok").await;
    let base = front(&board_url).await;
    let (cookies, token) = token_of(&base).await;
    let response = http()
        .post(format!("{base}/register"))
        .header("cookie", cookies)
        .form(&[
            ("username", "alice"),
            ("email", "a@example.org"),
            ("password", "secret11"),
            ("invitation", ""),
            ("token", &token),
        ])
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 303);
    let cookie = response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find(|raw| raw.starts_with("session="))
        .expect("the session is set")
        .to_owned();
    assert!(cookie.starts_with("session=tok9"), "{cookie}");
    assert_eq!(
        response
            .headers()
            .get("location")
            .unwrap()
            .to_str()
            .unwrap(),
        "/"
    );
    let sent = log
        .bodies()
        .into_iter()
        .find(|body| body.contains("username"))
        .unwrap_or_default();
    assert!(sent.contains("\"username\":\"alice\""), "{sent}");
    assert!(sent.contains("\"email\":\"a@example.org\""), "{sent}");
    assert!(sent.contains("\"password\":\"secret11\""), "{sent}");
    assert!(!sent.contains("invitation"), "{sent}");
}

#[tokio::test]
async fn a_registration_the_board_refuses_says_why() {
    let (board_url, _) = board("taken").await;
    let base = front(&board_url).await;
    let (cookies, token) = token_of(&base).await;
    let response = http()
        .post(format!("{base}/register"))
        .header("cookie", cookies)
        .form(&[
            ("username", "alice"),
            ("email", "a@example.org"),
            ("password", "secret11"),
            ("token", &token),
        ])
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 422);
    let page = response.text().await.unwrap();
    assert!(page.contains("username taken"), "{page}");
    assert!(page.contains("method=\"post\" action=\"/register\""));
}

#[tokio::test]
async fn a_form_without_a_token_is_refused() {
    let (board_url, log) = board("ok").await;
    let base = front(&board_url).await;
    let response = http()
        .post(format!("{base}/register"))
        .form(&[
            ("username", "alice"),
            ("email", "a@example.org"),
            ("password", "secret11"),
        ])
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 403);
    assert!(
        response
            .text()
            .await
            .unwrap()
            .contains("The form has expired")
    );
    assert!(!log.raws().iter().any(|r| r.contains("/api/register")));
}

#[tokio::test]
async fn the_sign_in_page_keeps_the_address_it_came_from() {
    let (board_url, _) = board("ok").await;
    let base = front(&board_url).await;
    let page = http()
        .get(format!("{base}/sign-in?return_to=/sections/general"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(page.contains("method=\"post\" action=\"/sign-in\""));
    assert!(page.contains("value=\"/sections/general\""));
    assert!(front::html::scripting_free(&page), "scripting: {page}");
}

#[tokio::test]
async fn a_sign_in_sets_the_session_cookie_and_returns_to_the_page() {
    let (board_url, _) = board("ok").await;
    let base = front(&board_url).await;
    let (cookies, token) = token_of(&base).await;
    let response = http()
        .post(format!("{base}/sign-in"))
        .header("cookie", cookies)
        .form(&[
            ("username", "alice"),
            ("password", "secret11"),
            ("return_to", "/sections/general"),
            ("token", &token),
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
        "/sections/general"
    );
    let cookie = response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find(|raw| raw.starts_with("session="))
        .expect("the session is set")
        .to_owned();
    assert!(cookie.starts_with("session=tok9"), "{cookie}");
}

#[tokio::test]
async fn a_signed_in_reader_is_named_in_the_masthead() {
    let (board_url, log) = board("ok").await;
    let base = front(&board_url).await;
    let page = http()
        .get(&base)
        .header("cookie", "session=tok9")
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(page.contains("Signed in as"), "{page}");
    assert!(page.contains("href=\"/u/alice\""), "{page}");
    assert!(page.contains("method=\"post\" action=\"/sign-out\""));
    assert!(log.raws().iter().any(
        |request| request.contains("GET /api/me ") && request.contains("cookie: session=tok9")
    ));
}

#[tokio::test]
async fn a_reader_without_a_session_is_offered_the_door() {
    let (board_url, log) = board("ok").await;
    let base = front(&board_url).await;
    let page = http()
        .get(&base)
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(page.contains("<a href=\"/sign-in\">Sign in</a>"), "{page}");
    assert!(
        page.contains("<a href=\"/register\">register</a>"),
        "{page}"
    );
    assert!(!log.raws().iter().any(|r| r.contains("/api/me")));
}

#[tokio::test]
async fn a_sign_out_drops_the_session_cookie() {
    let (board_url, log) = board("ok").await;
    let base = front(&board_url).await;
    let token = token_of(&base).await.1;
    let response = http()
        .post(format!("{base}/sign-out"))
        .header("cookie", format!("session=tok9; token={token}"))
        .form(&[("token", token.as_str())])
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 303);
    let cookie = response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find(|raw| raw.starts_with("session="))
        .expect("the board's answer is relayed")
        .to_owned();
    assert!(cookie.contains("Max-Age=0"), "{cookie}");
    assert!(
        log.raws()
            .iter()
            .any(|request| request.contains("POST /api/sign-out")
                && request.contains("cookie: session=tok9"))
    );
}
