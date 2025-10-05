use super::*;

#[derive(Deserialize)]
pub struct ReportRequest {
    pub kind: String,
    pub reason: String,
}

#[derive(Serialize)]
pub struct ReportResponse {
    pub id: String,
    pub topic_id: String,
    pub comment_id: Option<String>,
    pub reporter_username: String,
    pub kind: String,
    pub reason: String,
    pub created_at: String,
}

fn report_error(e: ReportError) -> (StatusCode, Json<ErrorResponse>) {
    match e {
        ReportError::TargetNotFound => error(StatusCode::NOT_FOUND, "target not found"),
        ReportError::AlreadyReported => error(StatusCode::CONFLICT, "already reported"),
        ReportError::TooMany => error(StatusCode::TOO_MANY_REQUESTS, "slow down"),
        ReportError::NotAuthorized => error(StatusCode::FORBIDDEN, "moderator role required"),
        ReportError::NotFound => error(StatusCode::NOT_FOUND, "report not found"),
        ReportError::AlreadyClosed => error(StatusCode::CONFLICT, "report already closed"),
        ReportError::Storage(_) => storage_unavailable(),
    }
}

async fn report_response(
    state: &AppState,
    report: &domain::Report,
) -> Result<ReportResponse, (StatusCode, Json<ErrorResponse>)> {
    let users = state.backend.users();
    let reporter = reporter_of(&*users, report.reporter_id())
        .await
        .map_err(|_| storage_unavailable())?
        .ok_or_else(|| error(StatusCode::INTERNAL_SERVER_ERROR, "reporter missing"))?;
    let created_at = report
        .created_at()
        .format(&Rfc3339)
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "bad timestamp"))?;
    Ok(ReportResponse {
        id: report.id().as_uuid().to_string(),
        topic_id: report.target().topic_id().as_uuid().to_string(),
        comment_id: report
            .target()
            .comment_id()
            .map(|c| c.as_uuid().to_string()),
        reporter_username: reporter.username().as_str().to_owned(),
        kind: report.kind().as_str().to_owned(),
        reason: report.reason().as_str().to_owned(),
        created_at,
    })
}

async fn create_report(
    state: &AppState,
    reporter: &domain::User,
    topic_id: TopicId,
    comment_id: Option<CommentId>,
    body: ReportRequest,
) -> Result<Json<ReportResponse>, (StatusCode, Json<ErrorResponse>)> {
    let kind = ReportKind::parse(&body.kind)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid kind"))?;
    let reason = Reason::parse(&body.reason)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid reason"))?;
    let reports = state.backend.reports();
    let topics = state.backend.topics();
    let comments = state.backend.comments();
    let report = report_content(
        &*reports,
        &*topics,
        &*comments,
        ReportId::new(uuid::Uuid::new_v4()),
        reporter,
        topic_id,
        comment_id,
        kind,
        reason,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(report_error)?;
    Ok(Json(report_response(state, &report).await?))
}

pub async fn report_topic_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<ReportRequest>,
) -> Result<Json<ReportResponse>, (StatusCode, Json<ErrorResponse>)> {
    create_report(&state, &current, TopicId::new(id), None, body).await
}

pub async fn report_comment_handler(
    State(state): State<AppState>,
    Path((topic_id, id)): Path<(uuid::Uuid, uuid::Uuid)>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<ReportRequest>,
) -> Result<Json<ReportResponse>, (StatusCode, Json<ErrorResponse>)> {
    create_report(
        &state,
        &current,
        TopicId::new(topic_id),
        Some(CommentId::new(id)),
        body,
    )
    .await
}

pub async fn list_reports_handler(
    State(state): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<PageParams>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<PagedResponse<ReportResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let page = to_page(&params)?;
    let reports = state.backend.reports();
    let list = list_open_reports(&*reports, &current, page)
        .await
        .map_err(report_error)?;
    let mut responses = Vec::with_capacity(list.items.len());
    for report in &list.items {
        responses.push(report_response(&state, report).await?);
    }
    Ok(Json(paged(&list, responses)))
}

pub async fn close_report_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<ReportResponse>, (StatusCode, Json<ErrorResponse>)> {
    let reports = state.backend.reports();
    let report = close_report(
        &*reports,
        &current,
        ReportId::new(id),
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(report_error)?;
    Ok(Json(report_response(&state, &report).await?))
}
