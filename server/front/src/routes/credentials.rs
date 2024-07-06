use super::*;

pub(super) async fn password_form(State(app): State<App>, headers: HeaderMap) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/settings/password").await;
    shown(
        &guard,
        &chrome,
        "Change password",
        &html::password_page(&chrome, None),
    )
}

#[derive(Deserialize)]
pub(super) struct PasswordForm {
    token: Option<String>,
    current_password: String,
    new_password: String,
}

pub(super) async fn change_password(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<PasswordForm>,
) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/settings/password").await;
    if !guard.allows(form.token.as_deref()) {
        return expired(&guard, &chrome);
    }
    let Some(session) = session_of(&headers) else {
        return sign_in_first(&guard, "/settings/password");
    };
    match app
        .api()
        .change_password(&session, &form.current_password, &form.new_password)
        .await
    {
        Ok(cookie) => went(&guard, &cookie, &home_of(chrome.account_name())),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => render(
            &guard,
            StatusCode::UNPROCESSABLE_ENTITY,
            html::page(
                &chrome,
                "Change password",
                &html::password_page(&chrome, Some(&error.to_string())),
            ),
        ),
    }
}

pub(super) async fn email_form(State(app): State<App>, headers: HeaderMap) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/settings/email").await;
    shown(
        &guard,
        &chrome,
        "Change the address",
        &html::email_page(&chrome, None),
    )
}

#[derive(Deserialize)]
pub(super) struct EmailForm {
    token: Option<String>,
    email: String,
}

pub(super) async fn request_email(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<EmailForm>,
) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/settings/email").await;
    if !guard.allows(form.token.as_deref()) {
        return expired(&guard, &chrome);
    }
    let Some(session) = session_of(&headers) else {
        return sign_in_first(&guard, "/settings/email");
    };
    match app.api().request_email_change(&session, &form.email).await {
        Ok(()) => render(&guard, StatusCode::OK, mailed(&chrome)),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => render(
            &guard,
            StatusCode::UNPROCESSABLE_ENTITY,
            html::page(
                &chrome,
                "Change the address",
                &html::email_page(&chrome, Some(&error.to_string())),
            ),
        ),
    }
}

#[derive(Deserialize)]
pub(super) struct CodeForm {
    token: Option<String>,
    code: String,
}

pub(super) async fn confirm_email(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<CodeForm>,
) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/settings/email").await;
    if !guard.allows(form.token.as_deref()) {
        return expired(&guard, &chrome);
    }
    match app.api().confirm_email(&form.code).await {
        Ok(user) => went(&guard, &None, &home_of(Some(&user.username))),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => render(
            &guard,
            StatusCode::UNPROCESSABLE_ENTITY,
            html::page(
                &chrome,
                "Change the address",
                &html::email_page(&chrome, Some(&error.to_string())),
            ),
        ),
    }
}

pub(super) async fn deregister_form(State(app): State<App>, headers: HeaderMap) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/settings/deregister").await;
    shown(
        &guard,
        &chrome,
        "Leave the board",
        &html::deregister_page(&chrome, None),
    )
}

pub(super) async fn deregister(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/settings/deregister").await;
    if !guard.allows(form.token.as_deref()) {
        return expired(&guard, &chrome);
    }
    let Some(session) = session_of(&headers) else {
        return sign_in_first(&guard, "/settings/deregister");
    };
    match app.api().deregister(&session).await {
        Ok(cookie) => went(&guard, &cookie, "/"),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => render(
            &guard,
            StatusCode::UNPROCESSABLE_ENTITY,
            html::page(
                &chrome,
                "Leave the board",
                &html::deregister_page(&chrome, Some(&error.to_string())),
            ),
        ),
    }
}

#[derive(Deserialize)]
pub(super) struct TokenForm {
    pub(super) token: Option<String>,
}

pub(super) async fn forgot_form(State(app): State<App>, headers: HeaderMap) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/forgot").await;
    shown(
        &guard,
        &chrome,
        "Recover a password",
        &html::forgot_page(&chrome, None),
    )
}

pub(super) async fn request_reset(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<EmailForm>,
) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/forgot").await;
    if !guard.allows(form.token.as_deref()) {
        return expired(&guard, &chrome);
    }
    match app.api().request_reset(&form.email).await {
        Ok(()) => render(&guard, StatusCode::OK, mailed(&chrome)),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => render(
            &guard,
            StatusCode::UNPROCESSABLE_ENTITY,
            html::page(
                &chrome,
                "Recover a password",
                &html::forgot_page(&chrome, Some(&error.to_string())),
            ),
        ),
    }
}

pub(super) async fn reset_form(
    State(app): State<App>,
    Query(query): Query<CodeQuery>,
    headers: HeaderMap,
) -> Response {
    let code = query.code.unwrap_or_default();
    let address = format!("/forgot/confirm?code={}", client::encode_path(&code));
    let (guard, chrome) = opened(&app, &headers, &address).await;
    shown(
        &guard,
        &chrome,
        "Choose a new password",
        &html::forgot_confirm_page(&chrome, &code, None),
    )
}

#[derive(Deserialize)]
pub(super) struct CodeQuery {
    code: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct NewPasswordForm {
    token: Option<String>,
    code: String,
    new_password: String,
}

pub(super) async fn confirm_reset(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<NewPasswordForm>,
) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/forgot/confirm").await;
    if !guard.allows(form.token.as_deref()) {
        return expired(&guard, &chrome);
    }
    match app
        .api()
        .reset_password(&form.code, &form.new_password)
        .await
    {
        Ok(()) => went(&guard, &None, "/sign-in"),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => render(
            &guard,
            StatusCode::UNPROCESSABLE_ENTITY,
            html::page(
                &chrome,
                "Choose a new password",
                &html::forgot_confirm_page(&chrome, &form.code, Some(&error.to_string())),
            ),
        ),
    }
}

pub(super) async fn activate_form(
    State(app): State<App>,
    Query(query): Query<CodeQuery>,
    headers: HeaderMap,
) -> Response {
    let code = query.code.unwrap_or_default();
    let (guard, chrome) = opened(&app, &headers, "/activate").await;
    shown(
        &guard,
        &chrome,
        "Activate an account",
        &html::activate_page(&chrome, &code, None),
    )
}

pub(super) async fn activate(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<CodeForm>,
) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/activate").await;
    if !guard.allows(form.token.as_deref()) {
        return expired(&guard, &chrome);
    }
    match app.api().activate(&form.code).await {
        Ok(_) => said(
            &guard,
            &chrome,
            StatusCode::OK,
            "The account is active",
            "The account is active now. Sign in to use it.",
        ),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => render(
            &guard,
            StatusCode::UNPROCESSABLE_ENTITY,
            html::page(
                &chrome,
                "Activate an account",
                &html::activate_page(&chrome, &form.code, Some(&error.to_string())),
            ),
        ),
    }
}

pub(super) async fn register_form(State(app): State<App>, headers: HeaderMap) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/register").await;
    shown(
        &guard,
        &chrome,
        "Register",
        &html::register_page(&chrome, None),
    )
}

#[derive(Deserialize)]
pub(super) struct RegisterForm {
    token: Option<String>,
    username: String,
    email: String,
    password: String,
    invitation: Option<String>,
}

pub(super) async fn register(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<RegisterForm>,
) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/register").await;
    if !guard.allows(form.token.as_deref()) {
        return expired(&guard, &chrome);
    }
    let mut body = client::RegisterBody::new(&form.username, &form.email, &form.password);
    if let Some(code) = form
        .invitation
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty())
    {
        body = body.invitation(code);
    }
    match app.api().register(&body).await {
        Ok(session) => signed_in(&session, "/"),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => render(
            &guard,
            StatusCode::UNPROCESSABLE_ENTITY,
            html::page(
                &chrome,
                "Register",
                &html::register_page(&chrome, Some(&error.to_string())),
            ),
        ),
    }
}

pub(super) async fn sign_in_form(
    State(app): State<App>,
    headers: HeaderMap,
    Query(query): Query<ReturnQuery>,
) -> Response {
    let address = return_to(query.return_to.as_deref());
    let (guard, chrome) = opened(&app, &headers, &address).await;
    shown(
        &guard,
        &chrome,
        "Sign in",
        &html::sign_in_page(&chrome, None),
    )
}

#[derive(Deserialize)]
pub(super) struct ReturnQuery {
    return_to: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct SignInForm {
    token: Option<String>,
    username: String,
    password: String,
    return_to: Option<String>,
}

pub(super) async fn sign_in(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<SignInForm>,
) -> Response {
    let address = return_to(form.return_to.as_deref());
    let (guard, chrome) = opened(&app, &headers, &address).await;
    if !guard.allows(form.token.as_deref()) {
        return expired(&guard, &chrome);
    }
    match app.api().sign_in(&form.username, &form.password).await {
        Ok(session) => signed_in(&session, &address),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => render(
            &guard,
            StatusCode::UNPROCESSABLE_ENTITY,
            html::page(
                &chrome,
                "Sign in",
                &html::sign_in_page(&chrome, Some(&error.to_string())),
            ),
        ),
    }
}

#[derive(Deserialize)]
pub(super) struct SignOutForm {
    token: Option<String>,
}

pub(super) async fn sign_out(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<SignOutForm>,
) -> Response {
    let (guard, chrome) = opened(&app, &headers, "/").await;
    if !guard.allows(form.token.as_deref()) {
        return expired(&guard, &chrome);
    }
    let gone = match session_of(&headers) {
        Some(session) => app.sign_out(&session).await,
        None => None,
    };
    let cookie = gone
        .unwrap_or_else(|| format!("{SESSION_COOKIE}=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax"));
    headed(
        StatusCode::SEE_OTHER,
        vec![
            (header::SET_COOKIE, cookie),
            (header::LOCATION, "/".to_owned()),
        ],
        None,
    )
}
