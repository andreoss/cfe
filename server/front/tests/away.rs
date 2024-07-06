mod shared;

use shared::{front, http};
use stub::{Answer, Reply, Stub};

const SUBJECT_ID: &str = "11111111-1111-1111-1111-111111111111";
const REMARK_ID: &str = "33333333-3333-3333-3333-333333333333";

const ME: &str = "{\"id\":\"7f2c\",\"username\":\"alice\",\"role\":\"operator\"}";

const ALICE: &str = concat!(
    "{\"id\":\"7f2c\",\"username\":\"alice\",\"bio\":\"Rust and forums.\",",
    "\"score\":12,\"role\":\"user\"}"
);

const SECTIONS: &str =
    "[{\"slug\":\"general\",\"title\":\"General\",\"topics_score\":\"0\",\"may_post\":true}]";

const SUBJECT: &str = concat!(
    "{\"id\":\"11111111-1111-1111-1111-111111111111\",",
    "\"section_slug\":\"general\",\"group_slug\":null,",
    "\"title\":\"Ports and adapters\",\"body\":\"the body of it\",",
    "\"tags\":[\"rust\"],\"author_username\":\"alice\",",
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
    "\"author_username\":\"alice\",",
    "\"created_at\":\"2024-06-07T11:12:13Z\",\"deleted\":false,",
    "\"deleted_reason\":null,\"edited\":false,\"ignored\":false}"
);

const REMARKS: &str = concat!(
    "{\"items\":[",
    "{\"id\":\"33333333-3333-3333-3333-333333333333\",",
    "\"topic_id\":\"11111111-1111-1111-1111-111111111111\",",
    "\"parent_id\":null,\"body\":\"a remark on it\",",
    "\"author_username\":\"alice\",",
    "\"created_at\":\"2024-06-07T11:12:13Z\",\"deleted\":false,",
    "\"deleted_reason\":null,\"edited\":false,\"ignored\":false}],",
    "\"page\":{\"number\":1,\"size\":20,\"total\":1,\"total_pages\":1,",
    "\"has_next\":false,\"has_previous\":false}}"
);

const AWAY: &str = "The board is not answering";

async fn board() -> String {
    let stub = Stub::serve(Answer::method_routed(move |method, path| {
        let (status, body): (&str, &str) = if method != "GET" {
            (
                "503 Service Unavailable",
                "{\"error\":\"storage unavailable\"}",
            )
        } else {
            match path {
                "/api/me" => ("200 OK", ME),
                "/api/sections" => ("200 OK", SECTIONS),
                "/api/topics/11111111-1111-1111-1111-111111111111" => ("200 OK", SUBJECT),
                "/api/topics/11111111-1111-1111-1111-111111111111/comments" => ("200 OK", REMARKS),
                "/api/topics/11111111-1111-1111-1111-111111111111/comments/33333333-3333-3333-3333-333333333333" => {
                    ("200 OK", REMARK)
                }
                "/api/users/alice" => ("200 OK", ALICE),
                _ if path.starts_with("/api/users/") => ("200 OK", ALICE),
                _ => ("200 OK", "[]"),
            }
        };
        Reply {
            status,
            content_type: "application/json",
            body: body.to_owned(),
            extra: Vec::new(),
        }
    }))
    .await;
    stub.base()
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

async fn posted(address: &str, fields: &[(&str, &str)], signed_in: bool) -> (u16, String) {
    let base = front(&board().await).await;
    let token = token_of(&base).await;
    let cookie = if signed_in {
        format!("token={token}; session=tok9")
    } else {
        format!("token={token}")
    };
    let mut form: Vec<(String, String)> = vec![("token".to_owned(), token.clone())];
    for (name, value) in fields {
        form.push(((*name).to_owned(), (*value).to_owned()));
    }
    let response = http()
        .post(format!("{base}{address}"))
        .header("cookie", cookie)
        .form(&form)
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    (status, response.text().await.unwrap())
}

async fn shows_the_board_away(address: &str, fields: &[(&str, &str)], signed_in: bool) {
    let (status, body) = posted(address, fields, signed_in).await;
    assert_eq!(status, 503, "{address}: {body}");
    assert!(body.contains(AWAY), "{address}: {body}");
}

#[tokio::test]
async fn a_registration_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away(
        "/register",
        &[
            ("username", "someone"),
            ("email", "someone@example.com"),
            ("password", "correcthorse"),
        ],
        false,
    )
    .await;
}

#[tokio::test]
async fn a_sign_in_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away(
        "/sign-in",
        &[("username", "alice"), ("password", "correcthorse")],
        false,
    )
    .await;
}

#[tokio::test]
async fn a_reset_request_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away("/forgot", &[("email", "alice@example.com")], false).await;
}

#[tokio::test]
async fn a_reset_confirmation_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away(
        "/forgot/confirm",
        &[("code", "abc123"), ("new_password", "correcthorse")],
        false,
    )
    .await;
}

#[tokio::test]
async fn an_activation_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away("/activate", &[("code", "abc123")], false).await;
}

#[tokio::test]
async fn a_password_change_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away(
        "/settings/password",
        &[
            ("current_password", "correcthorse"),
            ("new_password", "batterystaple"),
        ],
        true,
    )
    .await;
}

#[tokio::test]
async fn an_address_change_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away("/settings/email", &[("email", "alice@example.com")], true).await;
}

#[tokio::test]
async fn an_address_confirmation_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away("/settings/email/confirm", &[("code", "abc123")], true).await;
}

#[tokio::test]
async fn a_deregistration_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away("/settings/deregister", &[], true).await;
}

#[tokio::test]
async fn a_new_subject_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away(
        "/sections/general/post",
        &[("title", "A title for it"), ("body", "the body of it")],
        true,
    )
    .await;
}

#[tokio::test]
async fn a_new_remark_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away(
        &format!("/topics/{SUBJECT_ID}/comments"),
        &[("body", "a remark on it")],
        true,
    )
    .await;
}

#[tokio::test]
async fn a_subject_edit_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away(
        &format!("/topics/{SUBJECT_ID}/edit"),
        &[("title", "A mended title"), ("body", "the mended body")],
        true,
    )
    .await;
}

#[tokio::test]
async fn a_remark_edit_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away(
        &format!("/topics/{SUBJECT_ID}/comments/{REMARK_ID}/edit"),
        &[("body", "a mended remark")],
        true,
    )
    .await;
}

#[tokio::test]
async fn a_subject_removal_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away(
        &format!("/topics/{SUBJECT_ID}/delete"),
        &[("reason", "off topic")],
        true,
    )
    .await;
}

#[tokio::test]
async fn a_subject_restoration_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away(&format!("/topics/{SUBJECT_ID}/restore"), &[], true).await;
}

#[tokio::test]
async fn a_remark_removal_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away(
        &format!("/topics/{SUBJECT_ID}/comments/{REMARK_ID}/delete"),
        &[("reason", "off topic")],
        true,
    )
    .await;
}

#[tokio::test]
async fn a_remark_restoration_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away(
        &format!("/topics/{SUBJECT_ID}/comments/{REMARK_ID}/restore"),
        &[],
        true,
    )
    .await;
}

#[tokio::test]
async fn a_new_poll_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away(
        &format!("/topics/{SUBJECT_ID}/poll"),
        &[("question", "Which way?"), ("options", "Ports\nAdapters")],
        true,
    )
    .await;
}

#[tokio::test]
async fn a_bio_change_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away("/u/alice/bio", &[("bio", "Rust and forums.")], true).await;
}

#[tokio::test]
async fn a_standing_change_the_board_could_not_answer_shows_the_board_away() {
    shows_the_board_away("/u/alice/role", &[("role", "moderator")], true).await;
}
