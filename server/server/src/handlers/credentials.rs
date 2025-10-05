use super::*;

#[derive(Deserialize)]
pub struct ResetRequest {
    pub email: String,
}

#[derive(Deserialize)]
pub struct ResetConfirmRequest {
    pub code: String,
    pub new_password: String,
}

#[derive(Deserialize)]
pub struct ChangeEmailRequest {
    pub email: String,
}

#[derive(Deserialize)]
pub struct ConfirmRequest {
    pub code: String,
}

pub async fn request_reset_handler(
    State(state): State<AppState>,
    Json(body): Json<ResetRequest>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    if let Ok(address) = Email::parse(&body.email) {
        let users = state.backend.users();
        let tokens = state.backend.mail_tokens();
        request_password_reset(
            &*users,
            &*tokens,
            &crate::mail::Sha256Digest,
            &*state.mailer,
            domain::MailTokenId::new(uuid::Uuid::new_v4()),
            &address,
            crate::mail::generate_secret(),
            OffsetDateTime::now_utc(),
        )
        .await
        .map_err(|_| storage_unavailable())?;
    }
    Ok(StatusCode::ACCEPTED)
}

pub async fn reset_password_handler(
    State(state): State<AppState>,
    Json(body): Json<ResetConfirmRequest>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let new_password = Password::parse(&body.new_password)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid new password"))?;
    let users = state.backend.users();
    let tokens = state.backend.mail_tokens();
    let sessions = state.backend.sessions();
    reset_password(
        &*users,
        &*tokens,
        &*sessions,
        &crate::mail::Sha256Digest,
        &Argon2Hasher,
        &body.code,
        new_password,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid or expired code"))?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn request_email_change_handler(
    State(state): State<AppState>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<ChangeEmailRequest>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let address = Email::parse(&body.email)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid email"))?;
    let users = state.backend.users();
    let tokens = state.backend.mail_tokens();
    request_email_change(
        &*users,
        &*tokens,
        &crate::mail::Sha256Digest,
        &*state.mailer,
        domain::MailTokenId::new(uuid::Uuid::new_v4()),
        &current,
        &address,
        crate::mail::generate_secret(),
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|e| match e {
        ChangeEmailError::AddressTaken => error(StatusCode::CONFLICT, "address taken"),
        ChangeEmailError::Storage(_) => storage_unavailable(),
    })?;
    Ok(StatusCode::ACCEPTED)
}

pub async fn confirm_email_handler(
    State(state): State<AppState>,
    Json(body): Json<ConfirmRequest>,
) -> Result<Json<UserResponse>, (StatusCode, Json<ErrorResponse>)> {
    let users = state.backend.users();
    let tokens = state.backend.mail_tokens();
    let updated = confirm_email_change(
        &*users,
        &*tokens,
        &crate::mail::Sha256Digest,
        &body.code,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid or expired code"))?;
    Ok(to_response(&updated))
}

pub async fn confirm_activation_handler(
    State(state): State<AppState>,
    Json(body): Json<ConfirmRequest>,
) -> Result<Json<UserResponse>, (StatusCode, Json<ErrorResponse>)> {
    let users = state.backend.users();
    let tokens = state.backend.mail_tokens();
    let updated = confirm_activation(
        &*users,
        &*tokens,
        &crate::mail::Sha256Digest,
        &body.code,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid or expired code"))?;
    Ok(to_response(&updated))
}

#[derive(Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

pub async fn change_password_handler(
    State(state): State<AppState>,
    jar: CookieJar,
    CurrentUser(current): CurrentUser,
    Json(body): Json<ChangePasswordRequest>,
) -> Result<(CookieJar, Json<UserResponse>), (StatusCode, Json<ErrorResponse>)> {
    let new_password = Password::parse(&body.new_password)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid new password"))?;
    let users = state.backend.users();
    let sessions = state.backend.sessions();
    let updated = change_password(
        &*users,
        &*sessions,
        &Argon2Hasher,
        &current,
        &body.current_password,
        new_password,
    )
    .await
    .map_err(|e| match e {
        ChangePasswordError::WrongPassword => {
            error(StatusCode::UNAUTHORIZED, "wrong current password")
        }
        ChangePasswordError::Storage(_) => storage_unavailable(),
    })?;
    let token = start_session(&state, updated.id())
        .await
        .map_err(|_| storage_unavailable())?;
    Ok((jar.add(session_cookie(&token)), to_response(&updated)))
}

pub async fn deregister_handler(
    State(state): State<AppState>,
    jar: CookieJar,
    CurrentUser(current): CurrentUser,
) -> Result<(CookieJar, Json<UserResponse>), (StatusCode, Json<ErrorResponse>)> {
    let users = state.backend.users();
    let sessions = state.backend.sessions();
    let avatars = state.backend.avatars();
    clear_avatar(&*avatars, current.id())
        .await
        .map_err(|_| storage_unavailable())?;
    let gone = deregister(&*users, &*sessions, &current, OffsetDateTime::now_utc())
        .await
        .map_err(|_| storage_unavailable())?;
    Ok((jar.remove(Cookie::from(SESSION_COOKIE)), to_response(&gone)))
}

#[derive(Deserialize)]
pub struct UploadAvatarRequest {
    pub data: String,
}

#[derive(Serialize)]
pub struct AvatarStateResponse {
    pub has_avatar: bool,
}

pub async fn upload_avatar_handler(
    State(state): State<AppState>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<UploadAvatarRequest>,
) -> Result<Json<AvatarStateResponse>, (StatusCode, Json<ErrorResponse>)> {
    let raw = BASE64
        .decode(body.data.as_bytes())
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid encoding"))?;
    let avatar = Avatar::parse(raw).map_err(|e| match e {
        AvatarError::Empty => error(StatusCode::UNPROCESSABLE_ENTITY, "empty image"),
        AvatarError::TooLarge => error(StatusCode::PAYLOAD_TOO_LARGE, "image too large"),
        AvatarError::UnsupportedFormat => {
            error(StatusCode::UNSUPPORTED_MEDIA_TYPE, "unsupported image")
        }
    })?;
    let avatars = state.backend.avatars();
    set_avatar(&*avatars, current.id(), avatar)
        .await
        .map_err(|_| storage_unavailable())?;
    Ok(Json(AvatarStateResponse { has_avatar: true }))
}

pub async fn delete_avatar_handler(
    State(state): State<AppState>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<AvatarStateResponse>, (StatusCode, Json<ErrorResponse>)> {
    let avatars = state.backend.avatars();
    clear_avatar(&*avatars, current.id())
        .await
        .map_err(|_| storage_unavailable())?;
    Ok(Json(AvatarStateResponse { has_avatar: false }))
}
