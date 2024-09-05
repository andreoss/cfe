use super::*;

#[derive(Deserialize)]
pub(super) struct PageQuery {
    pub(super) page: Option<String>,
}

pub(super) struct Holding {
    pub(super) guard: Guard,
    pub(super) chrome: Chrome,
    pub(super) address: String,
    pub(super) session: String,
}

pub(super) async fn guarded(
    app: &App,
    headers: &HeaderMap,
    token: Option<&str>,
    address: &str,
) -> Result<Holding, Fault> {
    let guard = Guard::new(headers);
    let chrome = chrome_of(&guard, app, headers, address).await;
    if !guard.allows(token) {
        return Err(Fault::from(expired(&guard, &chrome)));
    }
    let Some(session) = session_of(headers) else {
        return Err(Fault::from(sign_in_first(&guard, address)));
    };
    Ok(Holding {
        guard,
        chrome,
        address: address.to_owned(),
        session,
    })
}

pub(super) async fn holding(
    app: &App,
    id: &str,
    headers: &HeaderMap,
    token: Option<&str>,
) -> Result<Holding, Fault> {
    guarded(app, headers, token, &topic_address(id, 1)).await
}

pub(super) fn settled<T>(
    holding: &Holding,
    title: &str,
    outcome: Result<T, client::ClientError>,
) -> Response {
    match outcome {
        Ok(_) => went(&holding.guard, &None, &holding.address),
        Err(error) => refused(&holding.guard, &holding.chrome, title, &error),
    }
}

pub(super) fn tags_of(raw: &str) -> Vec<String> {
    raw.split(|byte: char| byte == ',' || byte.is_whitespace())
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .map(|tag| tag.to_owned())
        .collect()
}

pub(super) fn see_other(guard: &Guard, address: &str) -> Response {
    went(guard, &None, address)
}

pub(super) fn nonempty(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|words| !words.is_empty())
        .map(|words| words.to_owned())
}

pub(super) fn text_of(raw: &Option<String>) -> &str {
    raw.as_deref().unwrap_or_default().trim()
}

pub(super) fn home_of(account: Option<&str>) -> String {
    match account {
        Some(name) => profile_address(name),
        None => "/".to_owned(),
    }
}

pub(super) fn went(guard: &Guard, cookie: &Option<String>, address: &str) -> Response {
    let mut parts = cookies(guard, cookie.as_deref());
    parts.push((header::LOCATION, address.to_owned()));
    headed(StatusCode::SEE_OTHER, parts, None)
}

pub(super) fn mailed(chrome: &Chrome) -> String {
    html::message(
        chrome,
        "Check your mail",
        "The board sent a secret to that address. Put it in the form on the page.",
    )
}

pub(super) fn sign_in_first(guard: &Guard, address: &str) -> Response {
    went(guard, &None, &format!("/sign-in?return_to={address}"))
}

pub(super) fn not_yours(chrome: &Chrome) -> String {
    html::message(
        chrome,
        "Not your page",
        "Only the account itself can change those words.",
    )
}

pub(super) fn signed_in(session: &client::Session, address: &str) -> Response {
    headed(
        StatusCode::SEE_OTHER,
        vec![
            (header::SET_COOKIE, session.cookie().to_owned()),
            (header::LOCATION, address.to_owned()),
        ],
        None,
    )
}

pub(super) fn expired(guard: &Guard, chrome: &Chrome) -> Response {
    said(
        guard,
        chrome,
        StatusCode::FORBIDDEN,
        "The form has expired",
        "Send the form again from the page it came from.",
    )
}

pub(super) fn unavailable(guard: &Guard, chrome: &Chrome, error: &client::ClientError) -> Response {
    away(guard, chrome, &error.to_string())
}

pub(super) fn away(guard: &Guard, chrome: &Chrome, words: &str) -> Response {
    said(
        guard,
        chrome,
        StatusCode::SERVICE_UNAVAILABLE,
        "The board is not answering",
        words,
    )
}

pub(super) fn server_side(error: &client::ClientError) -> bool {
    error.status().is_some_and(|status| status >= 500)
}

pub(super) fn refused(
    guard: &Guard,
    chrome: &Chrome,
    title: &str,
    error: &client::ClientError,
) -> Response {
    if server_side(error) {
        return away(guard, chrome, &error.to_string());
    }
    said(
        guard,
        chrome,
        StatusCode::UNPROCESSABLE_ENTITY,
        title,
        &error.to_string(),
    )
}

pub(super) async fn opened(app: &App, headers: &HeaderMap, return_to: &str) -> (Guard, Chrome) {
    let guard = Guard::new(headers);
    let chrome = chrome_of(&guard, app, headers, return_to).await;
    (guard, chrome)
}

pub(super) async fn chrome_of(
    guard: &Guard,
    app: &App,
    headers: &HeaderMap,
    return_to: &str,
) -> Chrome {
    dressed(guard, app, headers, theme_of(headers, app), return_to).await
}

pub(super) async fn dressed(
    guard: &Guard,
    app: &App,
    headers: &HeaderMap,
    theme: Theme,
    return_to: &str,
) -> Chrome {
    let account = match session_of(headers) {
        Some(session) => app.account(&session).await,
        None => None,
    };
    let chrome = Chrome::new(theme, guard.token()).return_to(return_to);
    match account {
        Some(account) => chrome.account(&account.username, &account.role),
        None => chrome,
    }
}

pub(super) fn session_of(headers: &HeaderMap) -> Option<String> {
    cookie_of(headers, SESSION_COOKIE)
}

pub(super) fn kept_address(address: &str, page: u32) -> String {
    if page <= 1 {
        address.to_owned()
    } else {
        format!("{address}?page={page}")
    }
}

pub(super) fn topic_address(id: &str, page: u32) -> String {
    kept_address(&html::subject_address(id), page)
}

pub(super) fn reports_address(page: u32) -> String {
    kept_address(html::REPORTS_ADDRESS, page)
}

pub(super) fn profile_address(username: &str) -> String {
    format!("/u/{}", client::encode_path(username))
}

pub(super) fn tag_address(name: &str, page: u32) -> String {
    kept_address(&format!("/tags/{}", client::encode_path(name)), page)
}

pub(super) fn archive_address(year: i32, month: u8, page: u32) -> String {
    kept_address(&html::archive_month_address(year, month), page)
}

pub(super) fn section_address(slug: &str, page: u32) -> String {
    kept_address(&format!("/sections/{}", client::encode_path(slug)), page)
}

pub(super) fn page_of(raw: Option<&str>) -> u32 {
    raw.and_then(|value| value.trim().parse::<u32>().ok())
        .filter(|number| (1..=LAST_PAGE).contains(number))
        .unwrap_or(1)
}

pub(super) fn said(
    guard: &Guard,
    chrome: &Chrome,
    status: StatusCode,
    title: &str,
    words: &str,
) -> Response {
    render(guard, status, html::message(chrome, title, words))
}

pub(super) fn shown(guard: &Guard, chrome: &Chrome, title: &str, body: &str) -> Response {
    render(guard, StatusCode::OK, html::page(chrome, title, body))
}

fn cookies(guard: &Guard, session: Option<&str>) -> Vec<(header::HeaderName, String)> {
    let mut parts = Vec::new();
    if let Some(token) = guard.set_cookie() {
        parts.push((header::SET_COOKIE, token));
    }
    if let Some(session) = session {
        parts.push((header::SET_COOKIE, session.to_owned()));
    }
    parts
}

pub(super) fn headed(
    status: StatusCode,
    parts: Vec<(header::HeaderName, String)>,
    body: Option<String>,
) -> Response {
    let mut headers = HeaderMap::new();
    for (name, value) in parts {
        match HeaderValue::from_str(&value) {
            Ok(value) => headers.append(name, value),
            Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        };
    }
    match body {
        Some(body) => (status, headers, Html(body)).into_response(),
        None => (status, headers).into_response(),
    }
}

pub(super) fn render(guard: &Guard, status: StatusCode, body: String) -> Response {
    headed(status, cookies(guard, None), Some(body))
}

pub(super) fn return_to(raw: Option<&str>) -> String {
    match raw {
        Some(value)
            if value.starts_with('/')
                && !value.starts_with("//")
                && !value.contains('\\')
                && !value.contains('\r')
                && !value.contains('\n') =>
        {
            value.to_owned()
        }
        _ => "/".to_owned(),
    }
}
