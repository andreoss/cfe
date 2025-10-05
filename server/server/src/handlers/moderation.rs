use super::*;

#[derive(Deserialize)]
pub struct BanRequest {
    pub reason: String,
    pub days: Option<i64>,
}

#[derive(Deserialize)]
pub struct WarnRequest {
    pub reason: String,
}

#[derive(Serialize)]
pub struct BanResponse {
    pub reason: String,
    pub until: Option<String>,
}

#[derive(Serialize)]
pub struct BanStateResponse {
    pub banned: bool,
    pub reason: Option<String>,
    pub until: Option<String>,
}

#[derive(Deserialize)]
pub struct BlockAddressRequest {
    pub addr: String,
    pub reason: String,
    pub days: Option<i64>,
    #[serde(default)]
    pub mode: Option<String>,
}

#[derive(Serialize)]
pub struct AddressBlockResponse {
    pub addr: String,
    pub reason: String,
    pub blocked_at: String,
    pub until: Option<String>,
    pub mode: String,
}

#[derive(Serialize)]
pub struct AddressPostResponse {
    pub username: String,
    pub addr: String,
    pub client: Option<String>,
    pub at: String,
}

#[derive(Deserialize)]
pub struct RemovePostsRequest {
    pub hours: i64,
    pub reason: String,
}

#[derive(Serialize)]
pub struct RemovePostsResponse {
    pub removed: usize,
}

#[derive(Serialize)]
pub struct WarningResponse {
    pub id: String,
    pub reason: String,
    pub created_at: String,
    pub acknowledged: bool,
}

pub(super) fn enforcement_error(e: EnforcementError) -> (StatusCode, Json<ErrorResponse>) {
    match e {
        EnforcementError::NotAuthorized => error(StatusCode::FORBIDDEN, "moderator role required"),
        EnforcementError::UserNotFound => error(StatusCode::NOT_FOUND, "user not found"),
        EnforcementError::NotYourself => error(StatusCode::UNPROCESSABLE_ENTITY, "not yourself"),
        EnforcementError::Storage(_) => storage_unavailable(),
    }
}

async fn find_user_id(
    state: &AppState,
    username: &str,
) -> Result<UserId, (StatusCode, Json<ErrorResponse>)> {
    let parsed = Username::parse(username)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid username"))?;
    let users = state.backend.users();
    users
        .find_by_username(&parsed)
        .await
        .map_err(|_| storage_unavailable())?
        .map(|u| u.id())
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "user not found"))
}

pub async fn ban_user_handler(
    State(state): State<AppState>,
    Path(username): Path<String>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<BanRequest>,
) -> Result<Json<BanResponse>, (StatusCode, Json<ErrorResponse>)> {
    let reason = Reason::parse(&body.reason)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid reason"))?;
    let target = find_user_id(&state, &username).await?;
    let now = OffsetDateTime::now_utc();
    let until = body.days.map(|d| now + Duration::days(d));
    let users = state.backend.users();
    let sessions = state.backend.sessions();
    let enforcement = state.backend.enforcement();
    let ban = ban_user(
        &*users,
        &*sessions,
        &*enforcement,
        &current,
        target,
        reason,
        now,
        until,
    )
    .await
    .map_err(enforcement_error)?;
    Ok(Json(BanResponse {
        reason: ban.reason().as_str().to_owned(),
        until: ban.until().and_then(|u| u.format(&Rfc3339).ok()),
    }))
}

pub async fn ban_state_handler(
    State(state): State<AppState>,
    Path(username): Path<String>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<BanStateResponse>, (StatusCode, Json<ErrorResponse>)> {
    if !current.role().is_moderator() {
        return Err(error(StatusCode::FORBIDDEN, "moderator role required"));
    }
    let target = find_user_id(&state, &username).await?;
    let enforcement = state.backend.enforcement();
    let ban = active_ban(&*enforcement, target, OffsetDateTime::now_utc())
        .await
        .map_err(enforcement_error)?;
    Ok(Json(ban_state_of(ban.as_ref())))
}

pub async fn lift_ban_handler(
    State(state): State<AppState>,
    Path(username): Path<String>,
    CurrentUser(current): CurrentUser,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let target = find_user_id(&state, &username).await?;
    let enforcement = state.backend.enforcement();
    lift_ban(&*enforcement, &current, target)
        .await
        .map_err(enforcement_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_address_blocks_handler(
    State(state): State<AppState>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<Vec<AddressBlockResponse>>, (StatusCode, Json<ErrorResponse>)> {
    if !current.role().is_moderator() {
        return Err(error(StatusCode::FORBIDDEN, "moderator role required"));
    }
    let abuse = state.backend.abuse();
    let blocks = list_address_blocks(&*abuse).await.map_err(abuse_error)?;
    let mut responses = Vec::with_capacity(blocks.len());
    for block in blocks {
        responses.push(block_response(&block)?);
    }
    Ok(Json(responses))
}

fn block_response(
    block: &domain::AddressBlock,
) -> Result<AddressBlockResponse, (StatusCode, Json<ErrorResponse>)> {
    Ok(AddressBlockResponse {
        addr: block.addr().as_str().to_owned(),
        reason: block.reason().as_str().to_owned(),
        blocked_at: block
            .blocked_at()
            .format(&Rfc3339)
            .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "bad timestamp"))?,
        until: block.until().and_then(|u| u.format(&Rfc3339).ok()),
        mode: block.mode().as_str().to_owned(),
    })
}

pub async fn block_address_handler(
    State(state): State<AppState>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<BlockAddressRequest>,
) -> Result<Json<AddressBlockResponse>, (StatusCode, Json<ErrorResponse>)> {
    let addr = Address::parse(&body.addr)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid address"))?;
    let reason = Reason::parse(&body.reason)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid reason"))?;
    let mode = match &body.mode {
        Some(raw) => BlockMode::parse(raw)
            .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid mode"))?,
        None => BlockMode::default(),
    };
    let now = OffsetDateTime::now_utc();
    let until = body.days.map(|d| now + Duration::days(d));
    let abuse = state.backend.abuse();
    let block = block_address(&*abuse, &current, addr, reason, now, until, mode)
        .await
        .map_err(abuse_error)?;
    Ok(Json(block_response(&block)?))
}

pub async fn lift_address_block_handler(
    State(state): State<AppState>,
    Path(addr): Path<String>,
    CurrentUser(current): CurrentUser,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let addr = Address::parse(&addr)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid address"))?;
    let abuse = state.backend.abuse();
    lift_address_block(&*abuse, &current, &addr)
        .await
        .map_err(abuse_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_address_posts_handler(
    State(state): State<AppState>,
    Path(addr): Path<String>,
    axum::extract::Query(params): axum::extract::Query<PageParams>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<PagedResponse<AddressPostResponse>>, (StatusCode, Json<ErrorResponse>)> {
    if !current.role().is_moderator() {
        return Err(error(StatusCode::FORBIDDEN, "moderator role required"));
    }
    let addr = Address::parse(&addr)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid address"))?;
    let page = to_page(&params)?;
    let abuse = state.backend.abuse();
    let users = state.backend.users();
    let posts = abuse
        .posts_from_address(&addr, page)
        .await
        .map_err(|_| storage_unavailable())?;
    let total = abuse
        .count_posts_from_address(&addr)
        .await
        .map_err(|_| storage_unavailable())?;
    let mut responses = Vec::with_capacity(posts.len());
    for post in &posts {
        let username = match users.find_by_id(post.user_id()).await {
            Ok(Some(user)) => user.username().as_str().to_owned(),
            Ok(None) => "unknown".to_owned(),
            Err(_) => return Err(storage_unavailable()),
        };
        responses.push(AddressPostResponse {
            username,
            addr: post.addr().as_str().to_owned(),
            client: post.client().map(|c| c.as_str().to_owned()),
            at: post
                .at()
                .format(&Rfc3339)
                .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "bad timestamp"))?,
        });
    }
    let list = app::Paged::new(posts, page, total);
    Ok(Json(paged(&list, responses)))
}

pub async fn remove_address_posts_handler(
    State(state): State<AppState>,
    Path(addr): Path<String>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<RemovePostsRequest>,
) -> Result<Json<RemovePostsResponse>, (StatusCode, Json<ErrorResponse>)> {
    if !current.role().is_moderator() {
        return Err(error(StatusCode::FORBIDDEN, "moderator role required"));
    }
    let addr = Address::parse(&addr)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid address"))?;
    if !(1..=168).contains(&body.hours) {
        return Err(error(StatusCode::UNPROCESSABLE_ENTITY, "invalid hours"));
    }
    let reason = Reason::parse(&body.reason)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid reason"))?;
    let now = OffsetDateTime::now_utc();
    let since = now - Duration::hours(body.hours);
    let abuse = state.backend.abuse();
    let topics = state.backend.topics();
    let comments = state.backend.comments();
    let removed = remove_posts_from_address(
        &*abuse, &*topics, &*comments, &current, &addr, since, reason, now,
    )
    .await
    .map_err(abuse_error)?;
    Ok(Json(RemovePostsResponse { removed }))
}

#[derive(Serialize)]
pub struct MaintenanceResponse {
    pub blocked: usize,
    pub dropped: usize,
}

pub async fn run_maintenance_now(
    state: &AppState,
) -> Result<MaintenanceResponse, (StatusCode, Json<ErrorResponse>)> {
    let users = state.backend.users();
    let enforcement = state.backend.enforcement();
    let report = app::run_maintenance(
        &*users,
        &*enforcement,
        state.maintenance,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|_| storage_unavailable())?;
    Ok(MaintenanceResponse {
        blocked: report.blocked,
        dropped: report.dropped,
    })
}

pub async fn run_maintenance_handler(
    State(state): State<AppState>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<MaintenanceResponse>, (StatusCode, Json<ErrorResponse>)> {
    if !current.role().is_moderator() {
        return Err(error(StatusCode::FORBIDDEN, "moderator role required"));
    }
    Ok(Json(run_maintenance_now(&state).await?))
}

pub async fn promote_handler(
    State(state): State<AppState>,
    Path(username): Path<String>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<UserResponse>, (StatusCode, Json<ErrorResponse>)> {
    let target = find_user_id(&state, &username).await?;
    let users = state.backend.users();
    let promoted = promote_to_moderator(&*users, &current, target)
        .await
        .map_err(enforcement_error)?;
    Ok(to_response(&promoted))
}

#[derive(Deserialize)]
pub struct SetRoleRequest {
    pub role: String,
}

pub async fn set_role_handler(
    State(state): State<AppState>,
    Path(username): Path<String>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<SetRoleRequest>,
) -> Result<Json<UserResponse>, (StatusCode, Json<ErrorResponse>)> {
    let role = domain::Role::parse(&body.role)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid role"))?;
    let target = find_user_id(&state, &username).await?;
    let users = state.backend.users();
    let updated = app::set_role(&*users, &current, target, role)
        .await
        .map_err(enforcement_error)?;
    Ok(to_response(&updated))
}

pub async fn warn_user_handler(
    State(state): State<AppState>,
    Path(username): Path<String>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<WarnRequest>,
) -> Result<Json<WarningResponse>, (StatusCode, Json<ErrorResponse>)> {
    let reason = Reason::parse(&body.reason)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid reason"))?;
    let target = find_user_id(&state, &username).await?;
    let users = state.backend.users();
    let enforcement = state.backend.enforcement();
    let warning = warn_user(
        &*users,
        &*enforcement,
        &current,
        domain::WarningId::new(uuid::Uuid::new_v4()),
        target,
        reason,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(enforcement_error)?;
    Ok(Json(WarningResponse {
        id: warning.id().as_uuid().to_string(),
        reason: warning.reason().as_str().to_owned(),
        created_at: warning
            .created_at()
            .format(&Rfc3339)
            .unwrap_or_else(|_| String::new()),
        acknowledged: warning.is_acknowledged(),
    }))
}

pub async fn my_warnings_handler(
    State(state): State<AppState>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<Vec<WarningResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let enforcement = state.backend.enforcement();
    Ok(Json(
        list_warnings(&*enforcement, current.id())
            .await
            .map_err(enforcement_error)?
            .into_iter()
            .map(|w| WarningResponse {
                id: w.id().as_uuid().to_string(),
                reason: w.reason().as_str().to_owned(),
                created_at: w
                    .created_at()
                    .format(&Rfc3339)
                    .unwrap_or_else(|_| String::new()),
                acknowledged: w.is_acknowledged(),
            })
            .collect(),
    ))
}

pub async fn acknowledge_warnings_handler(
    State(state): State<AppState>,
    CurrentUser(current): CurrentUser,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let enforcement = state.backend.enforcement();
    acknowledge_warnings(&*enforcement, current.id())
        .await
        .map_err(enforcement_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
pub struct IgnoreStateResponse {
    pub ignored: bool,
}

pub async fn ignore_user_handler(
    State(state): State<AppState>,
    Path(username): Path<String>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<IgnoreStateResponse>, (StatusCode, Json<ErrorResponse>)> {
    let target = find_user_id(&state, &username).await?;
    let users = state.backend.users();
    let enforcement = state.backend.enforcement();
    ignore_user(&*users, &*enforcement, &current, target)
        .await
        .map_err(enforcement_error)?;
    Ok(Json(IgnoreStateResponse { ignored: true }))
}

pub async fn stop_ignoring_handler(
    State(state): State<AppState>,
    Path(username): Path<String>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<IgnoreStateResponse>, (StatusCode, Json<ErrorResponse>)> {
    let target = find_user_id(&state, &username).await?;
    let enforcement = state.backend.enforcement();
    stop_ignoring(&*enforcement, &current, target)
        .await
        .map_err(enforcement_error)?;
    Ok(Json(IgnoreStateResponse { ignored: false }))
}

pub async fn ignore_state_handler(
    State(state): State<AppState>,
    Path(username): Path<String>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<IgnoreStateResponse>, (StatusCode, Json<ErrorResponse>)> {
    let target = find_user_id(&state, &username).await?;
    let enforcement = state.backend.enforcement();
    Ok(Json(IgnoreStateResponse {
        ignored: ignored_by(&*enforcement, current.id())
            .await
            .map_err(enforcement_error)?
            .contains(&target),
    }))
}

#[derive(Deserialize)]
pub struct SetRemarkRequest {
    pub text: String,
}

#[derive(Serialize)]
pub struct RemarkResponse {
    pub text: Option<String>,
}

#[derive(Serialize)]
pub struct RemarkListingResponse {
    pub subject_username: String,
    pub text: String,
    pub created_at: String,
}

pub async fn set_remark_handler(
    State(state): State<AppState>,
    Path(username): Path<String>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<SetRemarkRequest>,
) -> Result<Json<RemarkResponse>, (StatusCode, Json<ErrorResponse>)> {
    let subject = find_user_id(&state, &username).await?;
    let text = RemarkText::parse(&body.text)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid note"))?;
    let remarks = state.backend.remarks();
    let users = state.backend.users();
    let remark = set_remark(
        &*remarks,
        &*users,
        &current,
        subject,
        text,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|e| match e {
        RemarkError::SubjectNotFound => error(StatusCode::NOT_FOUND, "user not found"),
        RemarkError::NotYourself => error(StatusCode::UNPROCESSABLE_ENTITY, "not about yourself"),
        RemarkError::Storage(_) => storage_unavailable(),
    })?;
    Ok(Json(RemarkResponse {
        text: Some(remark.text().as_str().to_owned()),
    }))
}

pub async fn delete_remark_handler(
    State(state): State<AppState>,
    Path(username): Path<String>,
    CurrentUser(current): CurrentUser,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let subject = find_user_id(&state, &username).await?;
    let remarks = state.backend.remarks();
    clear_remark(&*remarks, &current, subject)
        .await
        .map_err(|_| storage_unavailable())?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn remark_handler(
    State(state): State<AppState>,
    Path(username): Path<String>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<RemarkResponse>, (StatusCode, Json<ErrorResponse>)> {
    let subject = find_user_id(&state, &username).await?;
    let remarks = state.backend.remarks();
    Ok(Json(RemarkResponse {
        text: remark_about(&*remarks, &current, subject)
            .await
            .map_err(|_| storage_unavailable())?
            .map(|r| r.text().as_str().to_owned()),
    }))
}

pub async fn list_remarks_handler(
    State(state): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<PageParams>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<PagedResponse<RemarkListingResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let page = to_page(&params)?;
    let remarks = state.backend.remarks();
    let users = state.backend.users();
    let list = list_remarks(&*remarks, &current, page)
        .await
        .map_err(|_| storage_unavailable())?;
    let mut responses = Vec::with_capacity(list.items.len());
    for remark in &list.items {
        let subject_username = match users.find_by_id(remark.subject_id()).await {
            Ok(Some(user)) => user.username().as_str().to_owned(),
            Ok(None) => "unknown".to_owned(),
            Err(_) => return Err(storage_unavailable()),
        };
        responses.push(RemarkListingResponse {
            subject_username,
            text: remark.text().as_str().to_owned(),
            created_at: remark
                .created_at()
                .format(&Rfc3339)
                .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "bad timestamp"))?,
        });
    }
    Ok(Json(paged(&list, responses)))
}

#[derive(Serialize)]
pub struct InvitationResponse {
    pub code: String,
    pub expires_at: String,
    pub spent: bool,
    pub spent_by: Option<String>,
}

#[derive(Serialize)]
pub struct InvitationPolicyResponse {
    pub required: bool,
}

async fn to_invitation_response(
    state: &AppState,
    invitation: &domain::Invitation,
) -> Result<InvitationResponse, (StatusCode, Json<ErrorResponse>)> {
    let spent_by = match invitation.spent_by() {
        Some(id) => match state.backend.users().find_by_id(id).await {
            Ok(Some(user)) => Some(user.username().as_str().to_owned()),
            Ok(None) => None,
            Err(_) => return Err(storage_unavailable()),
        },
        None => None,
    };
    Ok(InvitationResponse {
        code: invitation.code().as_str().to_owned(),
        expires_at: invitation
            .expires_at()
            .format(&Rfc3339)
            .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "bad timestamp"))?,
        spent: invitation.is_spent(),
        spent_by,
    })
}

pub async fn invitation_policy_handler(
    State(state): State<AppState>,
) -> Json<InvitationPolicyResponse> {
    Json(InvitationPolicyResponse {
        required: state.invitation_settings.required,
    })
}

pub async fn issue_invitation_handler(
    State(state): State<AppState>,
    CurrentUser(current): CurrentUser,
) -> Result<(StatusCode, Json<InvitationResponse>), (StatusCode, Json<ErrorResponse>)> {
    let invitations = state.backend.invitations();
    let invitation = issue_invitation(
        &*invitations,
        &current,
        &state.invitation_settings,
        domain::InvitationId::new(uuid::Uuid::new_v4()),
        InvitationCode::from_bytes(&crate::mail::generate_code_bytes()),
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|e| match e {
        IssueError::TooManyOutstanding => error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "too many unused invitations",
        ),
        IssueError::Storage(_) => storage_unavailable(),
    })?;
    let response = to_invitation_response(&state, &invitation).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn list_invitations_handler(
    State(state): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<PageParams>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<PagedResponse<InvitationResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let page = to_page(&params)?;
    let invitations = state.backend.invitations();
    let list = list_invitations(&*invitations, &current, page)
        .await
        .map_err(|_| storage_unavailable())?;
    let mut responses = Vec::with_capacity(list.items.len());
    for invitation in &list.items {
        responses.push(to_invitation_response(&state, invitation).await?);
    }
    Ok(Json(paged(&list, responses)))
}
