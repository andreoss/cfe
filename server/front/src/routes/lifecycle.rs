use super::*;

#[derive(Deserialize)]
pub(super) struct FlagForm {
    token: Option<String>,
    on: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct ScoreForm {
    pub(super) token: Option<String>,
    pub(super) score: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct MoveForm {
    token: Option<String>,
    group: Option<String>,
}

fn flag_of(raw: &Option<String>) -> bool {
    matches!(raw.as_deref().map(str::trim), Some("yes"))
}

pub(super) async fn publish_subject(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Response> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let outcome = app.api().publish(&held.session, &id).await;
    Ok(settled(&held, "The subject was not published", outcome))
}

pub(super) async fn pin_subject(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<FlagForm>,
) -> Result<Response, Response> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let outcome = app
        .api()
        .sticky(&held.session, &id, flag_of(&form.on))
        .await;
    Ok(settled(&held, "The subject was not pinned", outcome))
}

pub(super) async fn front_subject(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<FlagForm>,
) -> Result<Response, Response> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let outcome = app
        .api()
        .off_front(&held.session, &id, !flag_of(&form.on))
        .await;
    Ok(settled(&held, "The front page was not changed", outcome))
}

pub(super) async fn commit_subject(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<FlagForm>,
) -> Result<Response, Response> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let outcome = match flag_of(&form.on) {
        true => app.api().commit(&held.session, &id).await,
        false => app.api().uncommit(&held.session, &id).await,
    };
    Ok(settled(&held, "The subject was not committed", outcome))
}

pub(super) async fn resolve_subject(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<FlagForm>,
) -> Result<Response, Response> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let outcome = app
        .api()
        .resolved(&held.session, &id, flag_of(&form.on))
        .await;
    Ok(settled(&held, "The subject was not marked", outcome))
}

pub(super) async fn score_subject(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<ScoreForm>,
) -> Result<Response, Response> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let score = form
        .score
        .as_deref()
        .map(str::trim)
        .and_then(|raw| raw.parse::<i32>().ok())
        .unwrap_or(0);
    let outcome = app.api().postscore(&held.session, &id, score).await;
    Ok(settled(&held, "The score was not set", outcome))
}

pub(super) async fn move_subject(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<MoveForm>,
) -> Result<Response, Response> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let group = form.group.clone().unwrap_or_default();
    let outcome = app.api().move_to(&held.session, &id, &group).await;
    Ok(settled(&held, "The subject was not moved", outcome))
}
