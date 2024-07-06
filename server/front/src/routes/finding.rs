use super::*;

pub(super) async fn section_feed(
    State(app): State<App>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Response {
    let guard = Guard::new(&headers);
    let feed = match app.api().section_feed(&slug).await {
        Ok(feed) => feed,
        Err(error) => return xml_unavailable(&error),
    };
    match feed {
        Some(feed) => xml_response(&feed),
        None => {
            let chrome = chrome_of(&guard, &app, &headers, "/").await;
            said(
                &guard,
                &chrome,
                StatusCode::NOT_FOUND,
                "No such feed",
                "This board has no feed at that address.",
            )
        }
    }
}

pub(super) async fn tag_feed(
    State(app): State<App>,
    Path(name): Path<String>,
    headers: HeaderMap,
) -> Response {
    let guard = Guard::new(&headers);
    let feed = match app.api().tag_feed(&name).await {
        Ok(feed) => feed,
        Err(error) => return xml_unavailable(&error),
    };
    match feed {
        Some(feed) => xml_response(&feed),
        None => {
            let chrome = chrome_of(&guard, &app, &headers, "/").await;
            said(
                &guard,
                &chrome,
                StatusCode::NOT_FOUND,
                "No such feed",
                "This board has no feed at that address.",
            )
        }
    }
}

fn xml_response(feed: &client::Feed) -> Response {
    (
        [
            (header::CONTENT_TYPE, feed.content_type().to_owned()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
        ],
        feed.body().to_owned(),
    )
        .into_response()
}

fn xml_unavailable(error: &client::ClientError) -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8".to_owned())],
        error.to_string(),
    )
        .into_response()
}

#[derive(Deserialize)]
pub(super) struct SearchQuery {
    q: Option<String>,
    scope: Option<String>,
    order: Option<String>,
}

pub(super) async fn search(
    State(app): State<App>,
    Query(query): Query<SearchQuery>,
    headers: HeaderMap,
) -> Response {
    let words = query.q.unwrap_or_default();
    let criteria = client::Criteria::parse(&words, query.scope.as_deref(), query.order.as_deref());
    let address = crate::search_address(&criteria);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let hits = if words.trim().is_empty() {
        None
    } else {
        match app.api().search(&criteria).await {
            Ok(hits) => Some(hits),
            Err(error) => {
                return unavailable(&guard, &chrome, &error);
            }
        }
    };
    shown(
        &guard,
        &chrome,
        "Search",
        &html::search_page(&criteria, hits.as_deref()),
    )
}

pub(super) async fn archive(State(app): State<App>, headers: HeaderMap) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/archive").await;
    let session = session_of(&headers);
    match app.api().archive(session.as_deref()).await {
        Ok(months) => shown(&guard, &chrome, "Archive", &html::archive_page(&months)),
        Err(error) => unavailable(&guard, &chrome, &error),
    }
}

pub(super) async fn activity(State(app): State<App>, headers: HeaderMap) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/activity").await;
    let session = session_of(&headers);
    match app.api().activity(session.as_deref()).await {
        Ok(hits) => shown(&guard, &chrome, "Activity", &html::activity_page(&hits)),
        Err(error) => unavailable(&guard, &chrome, &error),
    }
}

pub(super) async fn archive_month(
    State(app): State<App>,
    Path((year, month)): Path<(i32, u8)>,
    Query(query): Query<PageQuery>,
    headers: HeaderMap,
) -> Response {
    let number = page_of(query.page.as_deref());
    let address = archive_address(year, month, number);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let session = session_of(&headers);
    match app
        .archive_month(year, month, number, session.as_deref())
        .await
    {
        Ok(Some(topics)) => shown(
            &guard,
            &chrome,
            &html::month_title(year, month),
            &html::archive_month_page(year, month, &topics),
        ),
        Ok(None) => said(
            &guard,
            &chrome,
            StatusCode::NOT_FOUND,
            "No such month",
            "This board holds no month at that address.",
        ),
        Err(error) => unavailable(&guard, &chrome, &error),
    }
}
