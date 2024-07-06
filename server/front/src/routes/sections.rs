use super::*;

pub(super) async fn section(
    State(app): State<App>,
    Path(slug): Path<String>,
    Query(query): Query<PageQuery>,
    headers: HeaderMap,
) -> Response {
    let number = page_of(query.page.as_deref());
    let address = section_address(&slug, number);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let Some(board) = (match app.section(&slug).await {
        Ok(board) => board,
        Err(error) => {
            return unavailable(&guard, &chrome, &error);
        }
    }) else {
        return said(
            &guard,
            &chrome,
            StatusCode::NOT_FOUND,
            "No such section",
            "This board has no section at that address.",
        );
    };
    match app.api().topics(&slug, number).await {
        Ok(topics) => shown(
            &guard,
            &chrome,
            &board.title,
            &html::topic_list(&board, &topics),
        ),
        Err(error) => unavailable(&guard, &chrome, &error),
    }
}

pub(super) async fn tag(
    State(app): State<App>,
    Path(name): Path<String>,
    Query(query): Query<PageQuery>,
    headers: HeaderMap,
) -> Response {
    let number = page_of(query.page.as_deref());
    let address = tag_address(&name, number);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let session = session_of(&headers);
    let record = match app.api().tag(&name, session.as_deref()).await {
        Ok(record) => record,
        Err(error) => {
            return unavailable(&guard, &chrome, &error);
        }
    };
    match app
        .api()
        .tag_topics(&name, number, session.as_deref())
        .await
    {
        Ok(topics) => shown(
            &guard,
            &chrome,
            &record.slug,
            &html::tag_page(&record, &topics, &chrome),
        ),
        Err(error) => unavailable(&guard, &chrome, &error),
    }
}

pub(super) async fn follow_tag(
    State(app): State<App>,
    Path(name): Path<String>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Response> {
    let held = guarded(
        &app,
        &headers,
        form.token.as_deref(),
        &tag_address(&name, 1),
    )
    .await?;
    let outcome = app.api().follow_tag(&held.session, &name).await;
    Ok(settled(&held, "The tag was not taken up", outcome))
}

pub(super) async fn unfollow_tag(
    State(app): State<App>,
    Path(name): Path<String>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Response> {
    let held = guarded(
        &app,
        &headers,
        form.token.as_deref(),
        &tag_address(&name, 1),
    )
    .await?;
    let outcome = app.api().unfollow_tag(&held.session, &name).await;
    Ok(settled(&held, "The tag was not left", outcome))
}

#[derive(Deserialize)]
pub(super) struct DescribeForm {
    token: Option<String>,
    description: Option<String>,
    means: Option<String>,
}

pub(super) async fn describe_tag(
    State(app): State<App>,
    Path(name): Path<String>,
    headers: HeaderMap,
    Form(form): Form<DescribeForm>,
) -> Result<Response, Response> {
    let held = guarded(
        &app,
        &headers,
        form.token.as_deref(),
        &tag_address(&name, 1),
    )
    .await?;
    let words = nonempty(form.description.as_deref());
    let means = nonempty(form.means.as_deref());
    let outcome = app
        .describe_tag(&held.session, &name, words.as_deref(), means.as_deref())
        .await;
    Ok(settled(&held, "The words were not kept", outcome))
}
