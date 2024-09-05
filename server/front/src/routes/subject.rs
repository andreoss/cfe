use super::*;

pub(super) async fn topic(
    State(app): State<App>,
    Path(id): Path<String>,
    Query(query): Query<PageQuery>,
    headers: HeaderMap,
) -> Response {
    let number = page_of(query.page.as_deref());
    let address = topic_address(&id, number);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let session = session_of(&headers);
    let Some(subject) = (match app.subject(session.as_deref(), &id).await {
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
    let holding = session.is_some();
    let pictures = app.api().images(&id).await.unwrap_or_default();
    let groups = app
        .api()
        .groups(&subject.section_slug)
        .await
        .unwrap_or_default();
    let poll = app
        .api()
        .poll(session.as_deref(), &id)
        .await
        .unwrap_or_default();
    let reactions = app
        .api()
        .topic_reactions(session.as_deref(), &id)
        .await
        .ok()
        .filter(|found| !found.counts.is_empty());
    match app.api().comments(&id, number, session.as_deref()).await {
        Ok(comments) => {
            let mut remark_reactions = BTreeMap::new();
            for remark in &comments.items {
                let found = app
                    .api()
                    .comment_reactions(session.as_deref(), &id, &remark.id)
                    .await;
                if let Some(found) = found.ok().filter(|found| !found.counts.is_empty()) {
                    remark_reactions.insert(remark.id.clone(), found);
                }
            }
            shown(
                &guard,
                &chrome,
                &subject.title,
                &html::subject_page(
                    &subject,
                    &comments,
                    &html::SubjectView {
                        holding,
                        answering: holding || app.anonymous(),
                        standing: chrome.standing().map(str::to_owned),
                        writer: chrome.account_name() == Some(subject.author_username.as_str()),
                        token: guard.token().to_owned(),
                        groups,
                        pictures,
                        poll,
                        reactions,
                        remark_reactions,
                    },
                ),
            )
        }
        Err(error) => unavailable(&guard, &chrome, &error),
    }
}

pub(super) async fn subject_pictures(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, Fault> {
    let address = format!("/topics/{}/images", client::encode_path(&id));
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
    let pictures = match app.api().images(&id).await {
        Ok(pictures) => pictures,
        Err(error) => {
            return Ok(unavailable(&guard, &chrome, &error));
        }
    };
    Ok(shown(
        &guard,
        &chrome,
        &format!("Pictures of {}", subject.title),
        &html::picture_page(&subject, &pictures, &chrome),
    ))
}

pub(super) async fn picture(
    State(app): State<App>,
    Path((id, picture_id)): Path<(String, String)>,
) -> Response {
    match app.api().image(&id, &picture_id).await {
        Ok(Some(picture)) => (
            [
                (header::CONTENT_TYPE, picture.content_type().to_owned()),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
            ],
            picture.bytes().to_vec(),
        )
            .into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

pub(super) async fn attach_picture(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    multipart: Multipart,
) -> Response {
    let address = format!("/topics/{}/images", client::encode_path(&id));
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let (token, bytes) = match uploaded(multipart).await {
        Some(found) => found,
        None => {
            return said(
                &guard,
                &chrome,
                StatusCode::BAD_REQUEST,
                "No picture was sent",
                "Choose a picture and send again.",
            );
        }
    };
    if !guard.allows(token.as_deref()) {
        return expired(&guard, &chrome);
    }
    let Some(session) = session_of(&headers) else {
        return sign_in_first(&guard, &address);
    };
    let encoded = BASE64.encode(bytes.as_slice());
    match app.api().attach_image(&session, &id, &encoded).await {
        Ok(_) => went(&guard, &None, &address),
        Err(error) => refused(&guard, &chrome, "The picture was not put up", &error),
    }
}

async fn uploaded(mut multipart: Multipart) -> Option<(Option<String>, Vec<u8>)> {
    let mut token = None;
    let mut bytes: Option<Vec<u8>> = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or_default().to_owned();
        match name.as_str() {
            "token" => token = field.text().await.ok(),
            _ => {
                if bytes.is_none() {
                    bytes = field.bytes().await.ok().map(|found| found.to_vec());
                }
            }
        }
    }
    bytes.map(|bytes| (token, bytes))
}

pub(super) async fn remove_picture(
    State(app): State<App>,
    Path((id, picture_id)): Path<(String, String)>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Fault> {
    let address = html::pictures_address(&id);
    let held = guarded(&app, &headers, form.token.as_deref(), &address).await?;
    let outcome = app
        .api()
        .remove_image(&held.session, &id, &picture_id)
        .await;
    Ok(settled(&held, "The picture was not taken down", outcome))
}

#[derive(Deserialize)]
pub(super) struct PollForm {
    token: Option<String>,
    question: Option<String>,
    options: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct VoteForm {
    token: Option<String>,
    option: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct ReactForm {
    token: Option<String>,
    kind: Option<String>,
}

pub(super) async fn poll_form(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, Fault> {
    let address = html::poll_form_address(&id);
    let (guard, chrome) = opened(&app, &headers, &address).await;
    let subject = held_subject(&app, &id, &guard, &chrome, &headers).await?;
    if app
        .api()
        .poll(session_of(&headers).as_deref(), &id)
        .await
        .ok()
        .flatten()
        .is_some()
    {
        return Ok(render(
            &guard,
            StatusCode::CONFLICT,
            html::message(
                &chrome,
                "The subject has a poll",
                "A subject carries one poll, and this one has it already.",
            ),
        ));
    }
    Ok(shown(
        &guard,
        &chrome,
        &format!("A poll on {}", subject.title),
        &html::poll_form_page(&subject, &chrome, None),
    ))
}

pub(super) async fn add_poll(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<PollForm>,
) -> Result<Response, Fault> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let question = form.question.clone().unwrap_or_default().trim().to_owned();
    let options: Vec<&str> = form
        .options
        .as_deref()
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if question.is_empty() || options.len() < 2 {
        let subject = match app.subject(Some(&held.session), &id).await {
            Ok(Some(subject)) => subject,
            _ => return Ok(went(&held.guard, &None, &held.address)),
        };
        return Ok(render(
            &held.guard,
            StatusCode::UNPROCESSABLE_ENTITY,
            html::page(
                &held.chrome,
                &format!("A poll on {}", subject.title),
                &html::poll_form_page(
                    &subject,
                    &held.chrome,
                    Some("A poll needs a question and at least two ways to answer."),
                ),
            ),
        ));
    }
    let outcome = app
        .api()
        .create_poll(&held.session, &id, &question, &options)
        .await;
    Ok(settled(&held, "The poll was not put up", outcome))
}

pub(super) async fn cast_vote(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<VoteForm>,
) -> Result<Response, Fault> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let Some(option) = form.option.as_deref().map(str::trim) else {
        return Ok(went(&held.guard, &None, &held.address));
    };
    if option.is_empty() {
        return Ok(went(&held.guard, &None, &held.address));
    }
    let outcome = app.api().vote(&held.session, &id, option).await;
    Ok(settled(&held, "The vote was not counted", outcome))
}

pub(super) async fn react_to_subject(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<ReactForm>,
) -> Result<Response, Fault> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let Some(kind) = kind_of(form.kind.as_deref()) else {
        return Ok(went(&held.guard, &None, &held.address));
    };
    let outcome = app.api().react_to_topic(&held.session, &id, kind).await;
    Ok(settled(&held, "The reaction was not kept", outcome))
}

pub(super) async fn clear_subject_reaction(
    State(app): State<App>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Fault> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let outcome = app.api().clear_topic_reaction(&held.session, &id).await;
    Ok(settled(&held, "The reaction was not taken away", outcome))
}

pub(super) async fn react_to_remark(
    State(app): State<App>,
    Path((id, remark)): Path<(String, String)>,
    headers: HeaderMap,
    Form(form): Form<ReactForm>,
) -> Result<Response, Fault> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let Some(kind) = kind_of(form.kind.as_deref()) else {
        return Ok(went(&held.guard, &None, &held.address));
    };
    let outcome = app
        .api()
        .react_to_comment(&held.session, &id, &remark, kind)
        .await;
    Ok(settled(&held, "The reaction was not kept", outcome))
}

pub(super) async fn clear_remark_reaction(
    State(app): State<App>,
    Path((id, remark)): Path<(String, String)>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Fault> {
    let held = holding(&app, &id, &headers, form.token.as_deref()).await?;
    let outcome = app
        .api()
        .clear_comment_reaction(&held.session, &id, &remark)
        .await;
    Ok(settled(&held, "The reaction was not taken away", outcome))
}

fn kind_of(raw: Option<&str>) -> Option<&str> {
    let kind = raw.map(str::trim)?;
    html::REACTIONS
        .iter()
        .find(|known| **known == kind)
        .copied()
}

pub(super) async fn held_subject(
    app: &App,
    id: &str,
    guard: &Guard,
    chrome: &Chrome,
    headers: &HeaderMap,
) -> Result<client::Subject, Fault> {
    match app.subject(session_of(headers).as_deref(), id).await {
        Ok(Some(subject)) => Ok(subject),
        Ok(None) => Err(Fault::from(said(
            guard,
            chrome,
            StatusCode::NOT_FOUND,
            "No such subject",
            "This board has no subject at that address.",
        ))),
        Err(error) => Err(Fault::from(unavailable(guard, chrome, &error))),
    }
}

pub(super) async fn held_remark(
    app: &App,
    topic: &str,
    id: &str,
    guard: &Guard,
    chrome: &Chrome,
    headers: &HeaderMap,
) -> Result<Comment, Fault> {
    let mut number = 1u32;
    loop {
        let session = session_of(headers);
        let remarks = match app.api().comments(topic, number, session.as_deref()).await {
            Ok(remarks) => remarks,
            Err(error) => {
                return Err(Fault::from(unavailable(guard, chrome, &error)));
            }
        };
        let known = remarks.items.into_iter().find(|said| said.id == id);
        if let Some(said) = known {
            return Ok(said);
        }
        if !remarks.page.has_next || number >= LAST_PAGE {
            return Err(Fault::from(said(
                guard,
                chrome,
                StatusCode::NOT_FOUND,
                "No such remark",
                "This subject has no such remark.",
            )));
        }
        number += 1;
    }
}

pub(super) fn remark_anchor(topic: &str, remark: &str) -> String {
    format!(
        "/topics/{}#remark-{}",
        client::encode_path(topic),
        client::encode_path(remark)
    )
}

pub(super) async fn answered_of(
    app: &App,
    id: &str,
    parent: Option<&str>,
    headers: &HeaderMap,
) -> Option<Comment> {
    let parent = parent?;
    let session = session_of(headers);
    let remarks = app.api().comments(id, 1, session.as_deref()).await.ok()?;
    remarks.items.into_iter().find(|remark| remark.id == parent)
}

pub(super) fn reply_address(id: &str, parent: Option<&str>) -> String {
    match parent {
        Some(parent) => format!(
            "{}?parent={}",
            html::reply_address(id),
            client::encode_path(parent)
        ),
        None => html::reply_address(id),
    }
}
