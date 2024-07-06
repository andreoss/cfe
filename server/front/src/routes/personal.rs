use super::*;

pub(super) async fn bookmarks(
    State(app): State<App>,
    Query(query): Query<PageQuery>,
    headers: HeaderMap,
) -> Response {
    let number = page_of(query.page.as_deref());
    let address = kept_address("/bookmarks", number);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let Some(session) = session_of(&headers) else {
        return sign_in_first(&guard, "/bookmarks");
    };
    match app.api().bookmarks(&session, number).await {
        Ok(topics) => shown(&guard, &chrome, "Bookmarks", &html::bookmarks_page(&topics)),
        Err(error) => unavailable(&guard, &chrome, &error),
    }
}

pub(super) async fn watched(
    State(app): State<App>,
    Query(query): Query<PageQuery>,
    headers: HeaderMap,
) -> Response {
    let number = page_of(query.page.as_deref());
    let address = kept_address("/watched", number);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let Some(session) = session_of(&headers) else {
        return sign_in_first(&guard, "/watched");
    };
    match app.api().watched(&session, number).await {
        Ok(topics) => shown(&guard, &chrome, "Watched", &html::watched_page(&topics)),
        Err(error) => unavailable(&guard, &chrome, &error),
    }
}

pub(super) async fn notifications(
    State(app): State<App>,
    Query(query): Query<PageQuery>,
    headers: HeaderMap,
) -> Response {
    let number = page_of(query.page.as_deref());
    let address = kept_address("/notifications", number);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let Some(session) = session_of(&headers) else {
        return sign_in_first(&guard, "/notifications");
    };
    let notices = match app.api().notifications(&session, number).await {
        Ok(notices) => notices,
        Err(error) => {
            return unavailable(&guard, &chrome, &error);
        }
    };
    match app.api().followed_tags(&session).await {
        Ok(tags) => shown(
            &guard,
            &chrome,
            "Notifications",
            &html::notifications_page(&notices, &tags, &chrome),
        ),
        Err(error) => unavailable(&guard, &chrome, &error),
    }
}

pub(super) async fn read_notification(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Response> {
    let held = guarded(&app, &headers, form.token.as_deref(), "/notifications").await?;
    let outcome = app.api().mark_read(&held.session, &id).await;
    Ok(settled(&held, "The notice was not marked read", outcome))
}
