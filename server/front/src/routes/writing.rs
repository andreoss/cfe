use super::*;

pub(super) async fn subject_form(
    State(app): State<App>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Response {
    let address = html::subject_form_address(&slug);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    if session_of(&headers).is_none() && !app.anonymous() {
        return sign_in_first(&guard, &address);
    }
    let Some(section) = (match app.section(&slug).await {
        Ok(section) => section,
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
    shown(
        &guard,
        &chrome,
        "Write a subject",
        &html::subject_form_page(&section, &chrome, None),
    )
}

#[derive(Deserialize)]
pub(super) struct SubjectForm {
    token: Option<String>,
    title: String,
    body: String,
    tags: Option<String>,
    draft: Option<String>,
}

pub(super) async fn add_subject(
    State(app): State<App>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    Form(form): Form<SubjectForm>,
) -> Response {
    let address = html::subject_form_address(&slug);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    if !guard.allows(form.token.as_deref()) {
        return expired(&guard, &chrome);
    }
    let session = match session_of(&headers) {
        Some(session) => session,
        None if app.anonymous() => String::new(),
        None => return sign_in_first(&guard, &address),
    };
    let Some(section) = (match app.section(&slug).await {
        Ok(section) => section,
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
    let tags = tags_of(form.tags.as_deref().unwrap_or(""));
    let mut body = client::NewSubject::new(form.title.trim(), &form.body);
    body = body.tags(&tags.iter().map(String::as_str).collect::<Vec<&str>>());
    if form.draft.is_some() {
        body = body.draft();
    }
    match app.api().create_topic(&session, &slug, &body).await {
        Ok(subject) => see_other(&guard, &topic_address(&subject.id, 1)),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => render(
            &guard,
            StatusCode::UNPROCESSABLE_ENTITY,
            html::page(
                &chrome,
                "Write a subject",
                &html::subject_form_page(&section, &chrome, Some(&error.to_string())),
            ),
        ),
    }
}

pub(super) async fn reply_form(
    State(app): State<App>,
    Path(id): Path<String>,
    Query(query): Query<ReplyQuery>,
    headers: HeaderMap,
) -> Response {
    let address = reply_address(&id, query.parent.as_deref());
    let (guard, chrome) = opened(&app, &headers, &address).await;
    if session_of(&headers).is_none() && !app.anonymous() {
        return sign_in_first(&guard, &address);
    }
    let Some(subject) = (match app.subject(session_of(&headers).as_deref(), &id).await {
        Ok(subject) => subject,
        Err(error) => {
            return unavailable(&guard, &chrome, &error);
        }
    }) else {
        return said(
            &guard,
            &chrome,
            StatusCode::NOT_FOUND,
            "No such subject",
            "This board has no subject at that address.",
        );
    };
    let answered = answered_of(&app, &id, query.parent.as_deref(), &headers).await;
    shown(
        &guard,
        &chrome,
        "Answer",
        &html::remark_form_page(&subject, answered.as_ref(), &chrome, None),
    )
}

#[derive(Deserialize)]
pub(super) struct ReplyQuery {
    parent: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct RemarkForm {
    token: Option<String>,
    body: String,
    parent_id: Option<String>,
}

pub(super) async fn add_comment(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<RemarkForm>,
) -> Response {
    let guard = Guard::new(&headers);
    let parent = form
        .parent_id
        .as_deref()
        .map(str::trim)
        .filter(|parent| !parent.is_empty());
    let address = reply_address(&id, parent);
    let chrome = chrome_of(&guard, &app, &headers, &address).await;
    if !guard.allows(form.token.as_deref()) {
        return expired(&guard, &chrome);
    }
    let session = match session_of(&headers) {
        Some(session) => session,
        None if app.anonymous() => String::new(),
        None => return sign_in_first(&guard, &address),
    };
    let mut body = client::NewRemark::new(&form.body);
    if let Some(parent_id) = parent {
        body = body.reply_to(parent_id);
    }
    match app.api().create_comment(&session, &id, &body).await {
        Ok(comment) => see_other(
            &guard,
            &format!(
                "/topics/{}#remark-{}",
                client::encode_path(&id),
                client::encode_path(&comment.id)
            ),
        ),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => {
            let subject: Option<client::Subject> = app
                .subject(session_of(&headers).as_deref(), &id)
                .await
                .unwrap_or_default();
            let page = match subject {
                Some(subject) => {
                    let answered = answered_of(&app, &id, parent, &headers).await;
                    html::remark_form_page(
                        &subject,
                        answered.as_ref(),
                        &chrome,
                        Some(&error.to_string()),
                    )
                }
                None => html::message(&chrome, "No such subject", &error.to_string()),
            };
            render(
                &guard,
                StatusCode::UNPROCESSABLE_ENTITY,
                html::page(&chrome, "Answer", &page),
            )
        }
    }
}
