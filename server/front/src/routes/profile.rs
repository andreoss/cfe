use super::*;

pub(super) async fn profile(
    State(app): State<App>,
    Path(username): Path<String>,
    headers: HeaderMap,
) -> Response {
    let address = profile_address(&username);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let Some(profile) = (match app.profile(&username).await {
        Ok(profile) => profile,
        Err(error) => {
            return unavailable(&guard, &chrome, &error);
        }
    }) else {
        return said(
            &guard,
            &chrome,
            StatusCode::NOT_FOUND,
            "No such account",
            "This board has no account at that name.",
        );
    };
    let own = chrome.account_name() == Some(profile.username.as_str());
    let moderator = chrome.standing() == Some("moderator");
    let view = html::ProfileView {
        own,
        has_avatar: app.avatar(&username).await.is_some(),
        ignored: ignored_of(&app, &headers, own, &username).await,
        ban: ban_of(&app, &headers, &chrome, &username).await,
        moderator,
        remark: remark_of(&app, &headers, moderator, &username).await,
    };
    shown(
        &guard,
        &chrome,
        &profile.username,
        &html::profile_page(&chrome, &profile, &view, None),
    )
}

async fn ignored_of(app: &App, headers: &HeaderMap, own: bool, username: &str) -> Option<bool> {
    if own {
        return None;
    }
    let session = session_of(headers)?;
    app.ignore_state(&session, username).await
}

pub(super) async fn avatar(State(app): State<App>, Path(username): Path<String>) -> Response {
    match app.avatar(&username).await {
        Some(picture) => (
            [
                (header::CONTENT_TYPE, picture.content_type().to_owned()),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
            ],
            picture.bytes().to_vec(),
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

#[derive(Deserialize)]
pub(super) struct BioForm {
    token: Option<String>,
    bio: Option<String>,
}

pub(super) async fn change_bio(
    State(app): State<App>,
    Path(username): Path<String>,
    headers: HeaderMap,
    Form(form): Form<BioForm>,
) -> Response {
    let address = profile_address(&username);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    if !guard.allows(form.token.as_deref()) {
        return expired(&guard, &chrome);
    }
    let Some(session) = session_of(&headers) else {
        return render(&guard, StatusCode::FORBIDDEN, not_yours(&chrome));
    };
    if chrome.account_name() != Some(username.as_str()) {
        return render(&guard, StatusCode::FORBIDDEN, not_yours(&chrome));
    }
    let words = form
        .bio
        .as_deref()
        .map(str::trim)
        .filter(|words| !words.is_empty())
        .map(|words| words.to_owned());
    match app.api().update_bio(&session, words.as_deref()).await {
        Ok(_) => (StatusCode::SEE_OTHER, [(header::LOCATION, address)]).into_response(),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => match app.profile(&username).await {
            Ok(Some(profile)) => render(
                &guard,
                StatusCode::UNPROCESSABLE_ENTITY,
                html::page(
                    &chrome,
                    &profile.username,
                    &html::profile_page(
                        &chrome,
                        &profile,
                        &html::ProfileView {
                            own: true,
                            has_avatar: app.avatar(&username).await.is_some(),
                            ignored: None,
                            ban: None,
                            moderator: false,
                            remark: None,
                        },
                        Some(&error.to_string()),
                    ),
                ),
            ),
            _ => said(
                &guard,
                &chrome,
                StatusCode::UNPROCESSABLE_ENTITY,
                "The words were not kept",
                &error.to_string(),
            ),
        },
    }
}
