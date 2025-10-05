use super::*;

pub async fn register_handler(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(body): Json<RegisterRequest>,
) -> Result<(CookieJar, Json<UserResponse>), (StatusCode, Json<ErrorResponse>)> {
    let username = Username::parse(&body.username)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid username"))?;
    let email = Email::parse(&body.email)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid email"))?;
    enforce_registration_challenge(
        &*state.challenge,
        body.challenge.as_deref(),
        state.challenge_rules,
    )
    .await
    .map_err(abuse_error)?;
    let repo = state.backend.users();
    let hasher = Argon2Hasher;
    let id = UserId::new(uuid::Uuid::new_v4());
    Password::parse(&body.password)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "password too short"))?;
    let invitations = state.backend.invitations();
    let offered = match body.invitation.as_deref() {
        None => None,
        Some(raw) => Some(
            InvitationCode::parse(raw)
                .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid invitation"))?,
        ),
    };
    let admission = admit(
        &*invitations,
        &state.invitation_settings,
        offered.as_ref(),
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(admission_error)?;
    if let Some(invitation) = admission.invitation()
        && !invitations
            .claim(invitation.id(), OffsetDateTime::now_utc())
            .await
            .map_err(|_| storage_unavailable())?
    {
        return Err(error(StatusCode::CONFLICT, "invitation already used"));
    }
    let registered = register(
        &*repo,
        &hasher,
        id,
        username,
        email,
        &body.password,
        &admission,
    )
    .await;
    let user = match registered {
        Ok(user) => user,
        Err(e) => {
            if let Some(invitation) = admission.invitation() {
                invitations
                    .release(invitation.id())
                    .await
                    .map_err(|_| storage_unavailable())?;
            }
            return Err(match e {
                RegisterError::UsernameTaken => error(StatusCode::CONFLICT, "username taken"),
                RegisterError::EmailTaken => error(StatusCode::CONFLICT, "email taken"),
                RegisterError::Storage(_) => storage_unavailable(),
            });
        }
    };
    if let Some(invitation) = admission.invitation() {
        invitations
            .attribute(invitation.id(), user.id())
            .await
            .map_err(|_| storage_unavailable())?;
    }
    let tokens = state.backend.mail_tokens();
    request_activation(
        &*tokens,
        &crate::mail::Sha256Digest,
        &*state.mailer,
        domain::MailTokenId::new(uuid::Uuid::new_v4()),
        &user,
        crate::mail::generate_secret(),
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|_| storage_unavailable())?;
    let token = start_session(&state, user.id())
        .await
        .map_err(|_| storage_unavailable())?;
    Ok((jar.add(session_cookie(&token)), to_response(&user)))
}

pub async fn sign_in_handler(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    jar: CookieJar,
    Json(body): Json<SignInRequest>,
) -> Result<(CookieJar, Json<UserResponse>), (StatusCode, Json<ErrorResponse>)> {
    let username = Username::parse(&body.username)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid username"))?;
    let repo = state.backend.users();
    let hasher = Argon2Hasher;
    let abuse = state.backend.abuse();
    let now = OffsetDateTime::now_utc();
    if let Some(addr) = &ip {
        enforce_sign_in_attempts(&*abuse, &username, addr, now, state.sign_in_limits)
            .await
            .map_err(|_| error(StatusCode::TOO_MANY_REQUESTS, "too many attempts"))?;
    }
    let attempt = sign_in(&*repo, &hasher, &username, &body.password).await;
    let user = match attempt {
        Ok(user) => user,
        Err(e) => {
            if let Some(addr) = &ip {
                record_sign_in_failure(&*abuse, &username, addr, now)
                    .await
                    .map_err(|_| storage_unavailable())?;
            }
            return Err(match e {
                SignInError::NotFound => error(StatusCode::UNAUTHORIZED, "invalid credentials"),
                SignInError::WrongPassword => {
                    error(StatusCode::UNAUTHORIZED, "invalid credentials")
                }
                SignInError::Storage(_) => storage_unavailable(),
            });
        }
    };
    clear_sign_in_failures(&*abuse, &username)
        .await
        .map_err(|_| storage_unavailable())?;
    let enforcement = state.backend.enforcement();
    if let Some(ban) = active_ban(&*enforcement, user.id(), now)
        .await
        .map_err(enforcement_error)?
    {
        return Err(error(
            StatusCode::FORBIDDEN,
            &format!("account suspended: {}", ban.reason().as_str()),
        ));
    }
    let token = start_session(&state, user.id())
        .await
        .map_err(|_| storage_unavailable())?;
    if let Some(addr) = &ip {
        notice_of_new_network(&*abuse, &*state.mailer, &user, addr, now)
            .await
            .map_err(|_| storage_unavailable())?;
    }
    Ok((jar.add(session_cookie(&token)), to_response(&user)))
}

pub async fn me_handler(
    OptionalUser(user): OptionalUser,
) -> Result<Json<Option<UserResponse>>, (StatusCode, Json<ErrorResponse>)> {
    Ok(Json(user.map(|who| to_response(&who).0)))
}

pub async fn sign_out_handler(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<CookieJar, (StatusCode, Json<ErrorResponse>)> {
    if let Some(cookie) = jar.get(SESSION_COOKIE)
        && let Ok(token) = SessionToken::parse(cookie.value())
    {
        let sessions = state.backend.sessions();
        if let Some(session) = sessions
            .find_by_token(&token)
            .await
            .map_err(|_| storage_unavailable())?
        {
            end_session(&*sessions, session.id())
                .await
                .map_err(|_| storage_unavailable())?;
        }
    }
    let removal = Cookie::build((SESSION_COOKIE, "")).path("/").build();
    Ok(jar.remove(removal))
}

pub async fn end_all_sessions_handler(
    State(state): State<AppState>,
    CurrentUser(current): CurrentUser,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let sessions = state.backend.sessions();
    end_every_session(&*sessions, &current)
        .await
        .map_err(|_| storage_unavailable())?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_profile_handler(
    State(state): State<AppState>,
    Path(username): Path<String>,
) -> Result<Json<ProfileResponse>, (StatusCode, Json<ErrorResponse>)> {
    let username = Username::parse(&username)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid username"))?;
    let repo = state.backend.users();
    let user = repo
        .find_by_username(&username)
        .await
        .map_err(|_| storage_unavailable())?
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "user not found"))?;
    Ok(to_profile_response(&user))
}

pub async fn update_bio_handler(
    State(state): State<AppState>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<UpdateBioRequest>,
) -> Result<Json<ProfileResponse>, (StatusCode, Json<ErrorResponse>)> {
    let bio = Bio::parse(body.bio.as_deref().unwrap_or(""))
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "bio too long"))?;
    let repo = state.backend.users();
    let updated = update_bio(&*repo, current.id(), bio)
        .await
        .map_err(|e| match e {
            UpdateBioError::NotFound => error(StatusCode::NOT_FOUND, "user not found"),
            UpdateBioError::Storage(_) => storage_unavailable(),
        })?;
    Ok(to_profile_response(&updated))
}
