use super::*;

#[derive(Deserialize)]
pub(super) struct SubjectEditForm {
    token: Option<String>,
    title: String,
    body: String,
    tags: Option<String>,
    minor: Option<String>,
}

pub(super) async fn subject_edit_form(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, Response> {
    let address = html::subject_edit_address(&id);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let Some(_session) = session_of(&headers) else {
        return Ok(sign_in_first(&guard, &address));
    };
    let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
    Ok(shown(
        &guard,
        &chrome,
        "Change a subject",
        &html::subject_edit_page(&subject, &chrome, None),
    ))
}

pub(super) async fn edit_subject(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<SubjectEditForm>,
) -> Result<Response, Response> {
    let address = html::subject_edit_address(&id);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    if !guard.allows(form.token.as_deref()) {
        return Ok(expired(&guard, &chrome));
    }
    let Some(session) = session_of(&headers) else {
        return Ok(sign_in_first(&guard, &address));
    };
    let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
    let tags = tags_of(form.tags.as_deref().unwrap_or(""));
    let mut body = client::SubjectEdit::new(form.title.trim(), &form.body);
    body = body.tags(&tags.iter().map(String::as_str).collect::<Vec<&str>>());
    if form.minor.is_some() {
        body = body.minor();
    }
    Ok(match app.api().edit_topic(&session, &id, &body).await {
        Ok(_) => see_other(&guard, &topic_address(&id, 1)),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => render(
            &guard,
            StatusCode::UNPROCESSABLE_ENTITY,
            html::page(
                &chrome,
                "Change a subject",
                &html::subject_edit_page(&subject, &chrome, Some(&error.to_string())),
            ),
        ),
    })
}

#[derive(Deserialize)]
pub(super) struct RemarkEditForm {
    token: Option<String>,
    body: String,
}

pub(super) async fn remark_edit_form(
    State(app): State<App>,
    Path((id, remark)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Response, Response> {
    let address = html::remark_edit_address(&id, &remark);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let Some(_session) = session_of(&headers) else {
        return Ok(sign_in_first(&guard, &address));
    };
    let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
    let said = held_remark(&app, &id, &remark, &guard, &chrome, &headers).await?;
    Ok(shown(
        &guard,
        &chrome,
        "Change a remark",
        &html::remark_edit_page(&subject, &said, &chrome, None),
    ))
}

pub(super) async fn edit_remark(
    State(app): State<App>,
    Path((id, remark)): Path<(String, String)>,
    headers: HeaderMap,
    Form(form): Form<RemarkEditForm>,
) -> Result<Response, Response> {
    let address = html::remark_edit_address(&id, &remark);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    if !guard.allows(form.token.as_deref()) {
        return Ok(expired(&guard, &chrome));
    }
    let Some(session) = session_of(&headers) else {
        return Ok(sign_in_first(&guard, &address));
    };
    let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
    let said = held_remark(&app, &id, &remark, &guard, &chrome, &headers).await?;
    Ok(
        match app
            .api()
            .edit_comment(&session, &id, &remark, &form.body)
            .await
        {
            Ok(_) => see_other(&guard, &remark_anchor(&id, &remark)),
            Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
            Err(error) => render(
                &guard,
                StatusCode::UNPROCESSABLE_ENTITY,
                html::page(
                    &chrome,
                    "Change a remark",
                    &html::remark_edit_page(&subject, &said, &chrome, Some(&error.to_string())),
                ),
            ),
        },
    )
}

#[derive(Deserialize)]
pub(super) struct RemovalForm {
    token: Option<String>,
    reason: String,
}

pub(super) async fn subject_removal_form(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, Response> {
    let address = html::removal_form_address(&id);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let Some(_session) = session_of(&headers) else {
        return Ok(sign_in_first(&guard, &address));
    };
    let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
    Ok(shown(
        &guard,
        &chrome,
        "Remove a subject",
        &html::removal_page(&subject, &chrome, None),
    ))
}

pub(super) async fn remove_subject(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<RemovalForm>,
) -> Result<Response, Response> {
    let address = html::removal_form_address(&id);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    if !guard.allows(form.token.as_deref()) {
        return Ok(expired(&guard, &chrome));
    }
    let Some(session) = session_of(&headers) else {
        return Ok(sign_in_first(&guard, &address));
    };
    let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
    let body = client::Removal::new(form.reason.trim());
    Ok(match app.api().delete_topic(&session, &id, &body).await {
        Ok(_) => see_other(&guard, &topic_address(&id, 1)),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => render(
            &guard,
            StatusCode::UNPROCESSABLE_ENTITY,
            html::page(
                &chrome,
                "Remove a subject",
                &html::removal_page(&subject, &chrome, Some(&error.to_string())),
            ),
        ),
    })
}

#[derive(Deserialize)]
pub(super) struct RestoreForm {
    token: Option<String>,
}

pub(super) async fn subject_restore_form(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, Response> {
    let address = html::restore_address(&id);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let Some(_session) = session_of(&headers) else {
        return Ok(sign_in_first(&guard, &address));
    };
    let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
    Ok(shown(
        &guard,
        &chrome,
        "Bring a subject back",
        &html::restore_page(&subject, &chrome, None),
    ))
}

pub(super) async fn restore_subject(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<RestoreForm>,
) -> Result<Response, Response> {
    let address = html::restore_address(&id);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    if !guard.allows(form.token.as_deref()) {
        return Ok(expired(&guard, &chrome));
    }
    let Some(session) = session_of(&headers) else {
        return Ok(sign_in_first(&guard, &address));
    };
    let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
    Ok(match app.api().restore_topic(&session, &id).await {
        Ok(_) => see_other(&guard, &topic_address(&id, 1)),
        Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
        Err(error) => render(
            &guard,
            StatusCode::UNPROCESSABLE_ENTITY,
            html::page(
                &chrome,
                "Bring a subject back",
                &html::restore_page(&subject, &chrome, Some(&error.to_string())),
            ),
        ),
    })
}

pub(super) async fn remark_removal_form(
    State(app): State<App>,
    Path((id, remark)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Response, Response> {
    let address = html::remark_removal_form_address(&id, &remark);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let Some(_session) = session_of(&headers) else {
        return Ok(sign_in_first(&guard, &address));
    };
    let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
    let said = held_remark(&app, &id, &remark, &guard, &chrome, &headers).await?;
    Ok(shown(
        &guard,
        &chrome,
        "Remove a remark",
        &html::remark_removal_page(&subject, &said, &chrome, None),
    ))
}

pub(super) async fn remove_remark(
    State(app): State<App>,
    Path((id, remark)): Path<(String, String)>,
    headers: HeaderMap,
    Form(form): Form<RemovalForm>,
) -> Result<Response, Response> {
    let address = html::remark_removal_form_address(&id, &remark);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    if !guard.allows(form.token.as_deref()) {
        return Ok(expired(&guard, &chrome));
    }
    let Some(session) = session_of(&headers) else {
        return Ok(sign_in_first(&guard, &address));
    };
    let said = held_remark(&app, &id, &remark, &guard, &chrome, &headers).await?;
    let body = client::Removal::new(form.reason.trim());
    Ok(
        match app
            .api()
            .delete_comment(&session, &id, &remark, &body)
            .await
        {
            Ok(_) => see_other(&guard, &remark_anchor(&id, &remark)),
            Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
            Err(error) => {
                let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
                render(
                    &guard,
                    StatusCode::UNPROCESSABLE_ENTITY,
                    html::page(
                        &chrome,
                        "Remove a remark",
                        &html::remark_removal_page(
                            &subject,
                            &said,
                            &chrome,
                            Some(&error.to_string()),
                        ),
                    ),
                )
            }
        },
    )
}

pub(super) async fn remark_restore_form(
    State(app): State<App>,
    Path((id, remark)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Response, Response> {
    let address = html::remark_restore_address(&id, &remark);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let Some(_session) = session_of(&headers) else {
        return Ok(sign_in_first(&guard, &address));
    };
    let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
    let said = held_remark(&app, &id, &remark, &guard, &chrome, &headers).await?;
    Ok(shown(
        &guard,
        &chrome,
        "Bring a remark back",
        &html::remark_restore_page(&subject, &said, &chrome, None),
    ))
}

pub(super) async fn restore_remark(
    State(app): State<App>,
    Path((id, remark)): Path<(String, String)>,
    headers: HeaderMap,
    Form(form): Form<RestoreForm>,
) -> Result<Response, Response> {
    let address = html::remark_restore_address(&id, &remark);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    if !guard.allows(form.token.as_deref()) {
        return Ok(expired(&guard, &chrome));
    }
    let Some(session) = session_of(&headers) else {
        return Ok(sign_in_first(&guard, &address));
    };
    let said = held_remark(&app, &id, &remark, &guard, &chrome, &headers).await?;
    Ok(
        match app.api().restore_comment(&session, &id, &remark).await {
            Ok(_) => see_other(&guard, &remark_anchor(&id, &remark)),
            Err(error) if server_side(&error) => away(&guard, &chrome, &error.to_string()),
            Err(error) => {
                let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
                render(
                    &guard,
                    StatusCode::UNPROCESSABLE_ENTITY,
                    html::page(
                        &chrome,
                        "Bring a remark back",
                        &html::remark_restore_page(
                            &subject,
                            &said,
                            &chrome,
                            Some(&error.to_string()),
                        ),
                    ),
                )
            }
        },
    )
}

pub(super) async fn history(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, Response> {
    let address = html::history_address(&id);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
    Ok(match app.api().topic_history(&id).await {
        Ok(versions) => shown(
            &guard,
            &chrome,
            "What changed",
            &html::history_page(&subject, &versions),
        ),
        Err(error) => unavailable(&guard, &chrome, &error),
    })
}

pub(super) async fn difference(
    State(app): State<App>,
    Path((id, version)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Response, Response> {
    let address = html::version_address(&id, &version);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
    let versions = match app.api().topic_history(&id).await {
        Ok(versions) => versions,
        Err(error) => {
            return Ok(unavailable(&guard, &chrome, &error));
        }
    };
    let Some(known) = versions.iter().find(|known| known.id == version) else {
        return Ok(said(
            &guard,
            &chrome,
            StatusCode::NOT_FOUND,
            "No such version",
            "This subject has no version at that address.",
        ));
    };
    Ok(match app.api().topic_difference(&id, &version).await {
        Ok(changes) => shown(
            &guard,
            &chrome,
            "What changed",
            &html::difference_page(&subject, known, &changes),
        ),
        Err(error) => unavailable(&guard, &chrome, &error),
    })
}
