use super::*;

#[derive(Deserialize)]
pub(super) struct BanForm {
    token: Option<String>,
    reason: Option<String>,
    days: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct ReasonForm {
    token: Option<String>,
    reason: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct StandingForm {
    token: Option<String>,
    role: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct RemarkAboutForm {
    token: Option<String>,
    text: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct ReportForm {
    token: Option<String>,
    kind: Option<String>,
    reason: Option<String>,
}

async fn moderating(
    app: &App,
    username: &str,
    headers: &HeaderMap,
    token: Option<&str>,
) -> Result<Holding, Response> {
    guarded(app, headers, token, &format!("/u/{username}")).await
}

pub(super) async fn ban_account(
    State(app): State<App>,
    Path(username): Path<String>,
    headers: HeaderMap,
    Form(form): Form<BanForm>,
) -> Result<Response, Response> {
    let held = moderating(&app, &username, &headers, form.token.as_deref()).await?;
    let days = text_of(&form.days).parse::<u32>().ok();
    let outcome = app
        .api()
        .ban(&held.session, &username, text_of(&form.reason), days)
        .await;
    Ok(settled(&held, "Ban an account", outcome))
}

pub(super) async fn lift_the_ban(
    State(app): State<App>,
    Path(username): Path<String>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Response> {
    let held = moderating(&app, &username, &headers, form.token.as_deref()).await?;
    let outcome = app.api().lift_ban(&held.session, &username).await;
    Ok(settled(&held, "Lift a ban", outcome))
}

pub(super) async fn warn_account(
    State(app): State<App>,
    Path(username): Path<String>,
    headers: HeaderMap,
    Form(form): Form<ReasonForm>,
) -> Result<Response, Response> {
    let held = moderating(&app, &username, &headers, form.token.as_deref()).await?;
    let outcome = app
        .api()
        .warn(&held.session, &username, text_of(&form.reason))
        .await;
    Ok(settled(&held, "Warn an account", outcome))
}

pub(super) async fn promote_account(
    State(app): State<App>,
    Path(username): Path<String>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Response> {
    let held = moderating(&app, &username, &headers, form.token.as_deref()).await?;
    let outcome = app.api().promote(&held.session, &username).await;
    Ok(settled(&held, "Promote an account", outcome))
}

pub(super) async fn set_standing(
    State(app): State<App>,
    Path(username): Path<String>,
    headers: HeaderMap,
    Form(form): Form<StandingForm>,
) -> Result<Response, Response> {
    let held = moderating(&app, &username, &headers, form.token.as_deref()).await?;
    let role = text_of(&form.role);
    let outcome = match role {
        "user" | "corrector" | "moderator" => {
            app.api().set_role(&held.session, &username, role).await
        }
        _ => {
            return Ok(said(
                &held.guard,
                &held.chrome,
                StatusCode::UNPROCESSABLE_ENTITY,
                "Standing",
                "The board knows no such standing.",
            ));
        }
    };
    Ok(settled(&held, "Set the standing", outcome))
}

pub(super) async fn ignore_account(
    State(app): State<App>,
    Path(username): Path<String>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Response> {
    let held = moderating(&app, &username, &headers, form.token.as_deref()).await?;
    let outcome = app.api().ignore(&held.session, &username).await;
    Ok(settled(&held, "Ignore an account", outcome))
}

pub(super) async fn stop_ignoring_account(
    State(app): State<App>,
    Path(username): Path<String>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Response> {
    let held = moderating(&app, &username, &headers, form.token.as_deref()).await?;
    let outcome = app.api().stop_ignoring(&held.session, &username).await;
    Ok(settled(&held, "Stop ignoring an account", outcome))
}

pub(super) async fn keep_remark(
    State(app): State<App>,
    Path(username): Path<String>,
    headers: HeaderMap,
    Form(form): Form<RemarkAboutForm>,
) -> Result<Response, Response> {
    let held = moderating(&app, &username, &headers, form.token.as_deref()).await?;
    let outcome = app
        .api()
        .set_remark(&held.session, &username, text_of(&form.text))
        .await;
    Ok(settled(&held, "Keep a remark", outcome))
}

pub(super) async fn take_remark_away(
    State(app): State<App>,
    Path(username): Path<String>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Response> {
    let held = moderating(&app, &username, &headers, form.token.as_deref()).await?;
    let outcome = app.api().clear_remark(&held.session, &username).await;
    Ok(settled(&held, "Take a remark away", outcome))
}

pub(super) async fn remark_of(
    app: &App,
    headers: &HeaderMap,
    moderator: bool,
    username: &str,
) -> Option<String> {
    if !moderator {
        return None;
    }
    let session = session_of(headers)?;
    app.remark(&session, username).await
}

pub(super) async fn ban_of(
    app: &App,
    headers: &HeaderMap,
    chrome: &Chrome,
    username: &str,
) -> Option<html::BanState> {
    if chrome.standing() != Some("moderator") {
        return None;
    }
    let session = session_of(headers)?;
    let ban = app.ban_state(&session, username).await;
    Some(match ban {
        Some(ban) => html::BanState {
            banned: true,
            reason: ban.reason,
            until: ban.until,
        },
        None => html::BanState {
            banned: false,
            reason: None,
            until: None,
        },
    })
}

const WARNINGS_ADDRESS: &str = "/me/warnings";

pub(super) async fn reports(
    State(app): State<App>,
    Query(query): Query<PageQuery>,
    headers: HeaderMap,
) -> Response {
    let number = page_of(query.page.as_deref());
    let address = reports_address(number);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let Some(session) = session_of(&headers) else {
        return sign_in_first(&guard, html::REPORTS_ADDRESS);
    };
    match app.api().reports(&session, number).await {
        Ok(page) => {
            let reports: Vec<html::ReportView> = page
                .items
                .into_iter()
                .map(|report| html::ReportView {
                    id: report.id,
                    topic_id: report.topic_id,
                    comment_id: report.comment_id,
                    reporter: report.reporter_username,
                    kind: report.kind,
                    reason: report.reason,
                    created_at: report.created_at,
                })
                .collect();
            shown(
                &guard,
                &chrome,
                "Open reports",
                &html::reports_page(&chrome, &reports, &page.page),
            )
        }
        Err(error) => unavailable(&guard, &chrome, &error),
    }
}

pub(super) async fn close_a_report(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Response> {
    let held = guarded(&app, &headers, form.token.as_deref(), html::REPORTS_ADDRESS).await?;
    let outcome = app.api().close_report(&held.session, &id).await;
    Ok(settled(&held, "Close a report", outcome))
}

pub(super) async fn report_subject(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<ReportForm>,
) -> Result<Response, Response> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let outcome = app
        .api()
        .report_topic(
            &held.session,
            &id,
            text_of(&form.kind),
            text_of(&form.reason),
        )
        .await;
    Ok(settled(&held, "Report a subject", outcome))
}

pub(super) async fn report_a_remark(
    State(app): State<App>,
    Path((id, remark)): Path<(String, String)>,
    headers: HeaderMap,
    Form(form): Form<ReportForm>,
) -> Result<Response, Response> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let outcome = app
        .api()
        .report_comment(
            &held.session,
            &id,
            &remark,
            text_of(&form.kind),
            text_of(&form.reason),
        )
        .await;
    Ok(settled(&held, "Report a remark", outcome))
}

pub(super) async fn warnings(State(app): State<App>, headers: HeaderMap) -> Response {
    let (guard, chrome) = opened(&app, &headers, WARNINGS_ADDRESS).await;
    let Some(session) = session_of(&headers) else {
        return sign_in_first(&guard, WARNINGS_ADDRESS);
    };
    match app.api().warnings(&session).await {
        Ok(warnings) => {
            let warnings: Vec<html::WarningView> = warnings
                .into_iter()
                .map(|warning| html::WarningView {
                    reason: warning.reason,
                    created_at: warning.created_at,
                    acknowledged: warning.acknowledged,
                })
                .collect();
            shown(
                &guard,
                &chrome,
                "Warnings",
                &html::warnings_page(&chrome, &warnings),
            )
        }
        Err(error) => unavailable(&guard, &chrome, &error),
    }
}

pub(super) async fn acknowledge_warnings(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Response> {
    let held = guarded(&app, &headers, form.token.as_deref(), WARNINGS_ADDRESS).await?;
    Ok(match app.api().acknowledge_warnings(&held.session).await {
        Ok(()) => see_other(&held.guard, WARNINGS_ADDRESS),
        Err(error) => unavailable(&held.guard, &held.chrome, &error),
    })
}
