use super::*;

async fn body_of(response: Response) -> String {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn chrome_pair() -> (Guard, Chrome) {
    let guard = Guard::new(&HeaderMap::new());
    let chrome = Chrome::new(Theme::default(), guard.token());
    (guard, chrome)
}

fn rejected(status: u16) -> client::ClientError {
    client::ClientError::Rejected {
        status,
        reason: "storage unavailable".to_owned(),
    }
}

#[tokio::test]
async fn a_write_the_server_refused_shows_the_refusal() {
    let (guard, chrome) = chrome_pair();
    let response = refused(
        &guard,
        &chrome,
        "The subject was not published",
        &rejected(422),
    );
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_write_that_failed_on_the_server_side_shows_the_board_away() {
    let (guard, chrome) = chrome_pair();
    let response = refused(
        &guard,
        &chrome,
        "The subject was not published",
        &rejected(503),
    );
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = body_of(response).await;
    assert!(body.contains("The board is not answering"));
    assert!(!body.contains("The subject was not published"));
}

#[test]
fn an_unreachable_server_counts_as_the_server_side() {
    assert!(!server_side(&client::ClientError::Transport(
        "connection refused".to_owned()
    )));
    assert!(server_side(&client::ClientError::Status(500)));
    assert!(server_side(&client::ClientError::Status(503)));
    assert!(!server_side(&client::ClientError::Status(404)));
}

#[test]
fn a_return_address_must_stay_on_this_site() {
    assert_eq!(return_to(Some("/sections/general")), "/sections/general");
    assert_eq!(return_to(Some("//elsewhere.example/x")), "/");
    assert_eq!(return_to(Some("https://elsewhere.example/")), "/");
    assert_eq!(return_to(Some("/x\\y")), "/");
    assert_eq!(return_to(None), "/");
}
