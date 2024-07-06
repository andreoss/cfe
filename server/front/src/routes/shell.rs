use super::*;

pub(super) async fn method_not_allowed(
    State(app): State<App>,
    headers: HeaderMap,
    request: Request,
    next: Next,
) -> Response {
    let response = next.run(request).await;
    if response.status() != StatusCode::METHOD_NOT_ALLOWED {
        return response;
    }
    let (guard, chrome) = opened(&app, &headers, "/").await;
    said(
        &guard,
        &chrome,
        StatusCode::METHOD_NOT_ALLOWED,
        "Wrong door",
        "This address does not answer to that method.",
    )
}

pub(super) async fn health(State(app): State<App>) -> Response {
    match app.api().health().await {
        Ok(()) => (StatusCode::NO_CONTENT, "ok").into_response(),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
            error.to_string(),
        )
            .into_response(),
    }
}

pub(super) async fn stylesheet() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        STYLESHEET,
    )
}

pub(super) async fn index(State(app): State<App>, headers: HeaderMap) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/").await;
    match app.api().sections().await {
        Ok(sections) => shown(&guard, &chrome, "Sections", &html::section_list(&sections)),
        Err(error) => unavailable(&guard, &chrome, &error),
    }
}

#[derive(Deserialize)]
pub(super) struct ThemeForm {
    theme: String,
    return_to: Option<String>,
    token: Option<String>,
}

pub(super) async fn set_theme(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<ThemeForm>,
) -> Response {
    let guard = Guard::new(&headers);
    let chrome = dressed(&guard, &app, &headers, app.default_theme(), "/")
        .await
        .return_to(&return_to(form.return_to.as_deref()));
    if !guard.allows(form.token.as_deref()) {
        return expired(&guard, &chrome);
    }
    let Some(theme) = Theme::parse(&form.theme) else {
        let known: Vec<&str> = Theme::ALL.iter().map(|theme| theme.name()).collect();
        return said(
            &guard,
            &chrome,
            StatusCode::BAD_REQUEST,
            "No such theme",
            &format!("Choose one of: {}.", known.join(", ")),
        );
    };
    let cookie = format!(
        "theme={}; Path=/; Max-Age=31536000; SameSite=Lax",
        theme.name()
    );
    headed(
        StatusCode::SEE_OTHER,
        vec![
            (header::SET_COOKIE, cookie),
            (header::LOCATION, return_to(form.return_to.as_deref())),
        ],
        None,
    )
}

pub(super) async fn not_found(State(app): State<App>, headers: HeaderMap) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/").await;
    said(
        &guard,
        &chrome,
        StatusCode::NOT_FOUND,
        "Nothing here",
        "This page does not exist.",
    )
}

pub(super) fn theme_of(headers: &HeaderMap, app: &App) -> Theme {
    let chosen = cookie_of(headers, "theme");
    app.theme_for(chosen.as_deref())
}
