use super::*;

pub async fn list_comments_handler(
    State(state): State<AppState>,
    Path(topic_id): Path<uuid::Uuid>,
    axum::extract::Query(params): axum::extract::Query<PageParams>,
    OptionalUser(viewer): OptionalUser,
) -> Result<Json<PagedResponse<CommentResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let page = to_page(&params)?;
    let comments = state.backend.comments();
    let list = list_comments(&*comments, TopicId::new(topic_id), page)
        .await
        .map_err(|_| storage_unavailable())?;
    let ignored = match &viewer {
        Some(user) => {
            let enforcement = state.backend.enforcement();
            ignored_by(&*enforcement, user.id())
                .await
                .map_err(enforcement_error)?
        }
        None => Vec::new(),
    };
    let mut responses = Vec::with_capacity(list.items.len());
    for comment in &list.items {
        let mut response = comment_response(&state, comment).await?;
        if ignored.contains(&comment.author_id()) {
            response.body = String::new();
            response.ignored = true;
        }
        responses.push(response);
    }
    Ok(Json(paged(&list, responses)))
}

pub async fn post_comment_handler(
    State(state): State<AppState>,
    Path(topic_id): Path<uuid::Uuid>,
    Author(current): Author,
    ClientIp(ip): ClientIp,
    ClientAgent(client): ClientAgent,
    Json(body): Json<CreateCommentRequest>,
) -> Result<Json<CommentResponse>, (StatusCode, Json<ErrorResponse>)> {
    let comment_body = Body::parse(&body.body)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid body"))?;
    let parent_id = body
        .parent_id
        .map(|raw| {
            uuid::Uuid::parse_str(&raw)
                .map(CommentId::new)
                .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid parent_id"))
        })
        .transpose()?;
    let now = OffsetDateTime::now_utc();
    let abuse = state.backend.abuse();
    if let Some(addr) = &ip {
        enforce_posting(
            &*abuse,
            &*state.challenge,
            &current,
            addr,
            body.challenge.as_deref(),
            now,
            state.limits_for(&current),
            state.challenge_rules,
        )
        .await
        .map_err(abuse_error)?;
    }
    let topics = state.backend.topics();
    let comments = state.backend.comments();
    let notifications = state.backend.notifications();
    let sections = state.backend.sections();
    let author = current.id();
    let comment = post_comment(
        &*sections,
        &*topics,
        &*comments,
        &*notifications,
        CommentId::new(uuid::Uuid::new_v4()),
        domain::NotificationId::new(uuid::Uuid::new_v4()),
        TopicId::new(topic_id),
        &current,
        parent_id,
        comment_body,
        now,
    )
    .await
    .map_err(|e| match e {
        PostCommentError::TopicNotFound => error(StatusCode::NOT_FOUND, "topic not found"),
        PostCommentError::ParentNotFound => error(StatusCode::NOT_FOUND, "parent not found"),
        PostCommentError::ParentInDifferentTopic => error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "parent in different topic",
        ),
        PostCommentError::Restricted => error(StatusCode::FORBIDDEN, "not allowed to comment"),
        PostCommentError::Storage(_) => storage_unavailable(),
    })?;
    let already_told = match comment.parent_id() {
        Some(parent_id) => comments
            .find_by_id(parent_id)
            .await
            .map_err(|_| storage_unavailable())?
            .map(|c| c.author_id()),
        None => Some(
            topics
                .find_by_id(TopicId::new(topic_id))
                .await
                .map_err(|_| storage_unavailable())?
                .map(|t| t.author_id())
                .unwrap_or(author),
        ),
    }
    .unwrap_or(author);
    let watches = state.backend.watches();
    notify_watchers(
        &*watches,
        &*notifications,
        TopicId::new(topic_id),
        comment.id(),
        author,
        already_told,
        || domain::NotificationId::new(uuid::Uuid::new_v4()),
        now,
    )
    .await
    .map_err(watch_error)?;
    let users = state.backend.users();
    let watchers: Vec<domain::UserId> = watches
        .watchers(TopicId::new(topic_id))
        .await
        .map_err(|_| storage_unavailable())?;
    let mut told: Vec<domain::UserId> = vec![already_told];
    told.extend(watchers);
    notify_mentioned(
        &*users,
        &*notifications,
        comment.body().as_str(),
        TopicId::new(topic_id),
        comment.id(),
        author,
        &told,
        || domain::NotificationId::new(uuid::Uuid::new_v4()),
        now,
    )
    .await
    .map_err(|_| storage_unavailable())?;
    if let Some(addr) = &ip {
        record_post(
            &*abuse,
            author,
            addr,
            client.as_ref(),
            Some(domain::PostRef::Comment(comment.id())),
            now,
        )
        .await
        .map_err(abuse_error)?;
    }
    Ok(Json(comment_response(&state, &comment).await?))
}

pub async fn delete_topic_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<DeleteRequest>,
) -> Result<Json<TopicResponse>, (StatusCode, Json<ErrorResponse>)> {
    let reason = Reason::parse(&body.reason)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid reason"))?;
    let penalty = chosen_penalty(body.penalty)?;
    let topics = state.backend.topics();
    let users = state.backend.users();
    let topic = delete_topic(
        &*topics,
        &*users,
        &current,
        TopicId::new(id),
        reason,
        penalty,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|e| match e {
        DeleteError::NotFound => error(StatusCode::NOT_FOUND, "topic not found"),
        DeleteError::NotAuthorized => error(StatusCode::FORBIDDEN, "moderator role required"),
        DeleteError::Storage(_) => storage_unavailable(),
    })?;
    topic_response(&state, &topic).await
}

pub async fn delete_comment_handler(
    State(state): State<AppState>,
    Path((_topic_id, id)): Path<(uuid::Uuid, uuid::Uuid)>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<DeleteRequest>,
) -> Result<Json<CommentResponse>, (StatusCode, Json<ErrorResponse>)> {
    let reason = Reason::parse(&body.reason)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid reason"))?;
    let penalty = chosen_penalty(body.penalty)?;
    let comments = state.backend.comments();
    let users = state.backend.users();
    let comment = delete_comment(
        &*comments,
        &*users,
        &current,
        CommentId::new(id),
        reason,
        penalty,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|e| match e {
        DeleteError::NotFound => error(StatusCode::NOT_FOUND, "comment not found"),
        DeleteError::NotAuthorized => error(StatusCode::FORBIDDEN, "moderator role required"),
        DeleteError::Storage(_) => storage_unavailable(),
    })?;
    Ok(Json(comment_response(&state, &comment).await?))
}

pub async fn restore_comment_handler(
    State(state): State<AppState>,
    Path((_topic_id, id)): Path<(uuid::Uuid, uuid::Uuid)>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<CommentResponse>, (StatusCode, Json<ErrorResponse>)> {
    let comments = state.backend.comments();
    let users = state.backend.users();
    let comment = restore_comment(&*comments, &*users, &current, CommentId::new(id))
        .await
        .map_err(restore_error)?;
    Ok(Json(comment_response(&state, &comment).await?))
}

pub async fn set_postscore_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<SetPostscoreRequest>,
) -> Result<Json<TopicResponse>, (StatusCode, Json<ErrorResponse>)> {
    let topics = state.backend.topics();
    let topic = set_postscore(
        &*topics,
        &current,
        TopicId::new(id),
        domain::PostScore::from_db(body.postscore),
    )
    .await
    .map_err(|e| match e {
        SetPostscoreError::NotFound => error(StatusCode::NOT_FOUND, "topic not found"),
        SetPostscoreError::NotAuthorized => error(StatusCode::FORBIDDEN, "moderator role required"),
        SetPostscoreError::Storage(_) => storage_unavailable(),
    })?;
    topic_response(&state, &topic).await
}

pub async fn edit_topic_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<EditTopicRequest>,
) -> Result<Json<TopicResponse>, (StatusCode, Json<ErrorResponse>)> {
    let title = Title::parse(&body.title)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid title"))?;
    let topic_body = Body::parse(&body.body)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid body"))?;
    let tags = TagSet::parse(&body.tags)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid tags"))?;
    let topics = state.backend.topics();
    let now = OffsetDateTime::now_utc();
    let versions = state.backend.versions();
    let topic = edit_topic(
        &*topics,
        &*versions,
        &current,
        TopicId::new(id),
        title.clone(),
        topic_body.clone(),
        tags.clone(),
        domain::VersionId::new(uuid::Uuid::new_v4()),
        now,
    )
    .await
    .map_err(edit_error)?;
    let topic = if body.minor {
        let edited = topic.with_edit(title, topic_body, tags, Revision::minor(current.id(), now));
        topics
            .update(&edited)
            .await
            .map_err(|_| storage_unavailable())?;
        edited
    } else {
        topic
    };
    topic_response(&state, &topic).await
}

fn flag_error(e: app::FlagError) -> (StatusCode, Json<ErrorResponse>) {
    match e {
        app::FlagError::NotFound => error(StatusCode::NOT_FOUND, "topic not found"),
        app::FlagError::NotAuthorized => error(StatusCode::FORBIDDEN, "not allowed"),
        app::FlagError::Storage(_) => storage_unavailable(),
    }
}

pub async fn publish_topic_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<TopicResponse>, (StatusCode, Json<ErrorResponse>)> {
    let topics = state.backend.topics();
    let topic = publish_draft(&*topics, &current, TopicId::new(id))
        .await
        .map_err(flag_error)?;
    topic_response(&state, &topic).await
}

pub async fn set_sticky_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<SetStickyRequest>,
) -> Result<Json<TopicResponse>, (StatusCode, Json<ErrorResponse>)> {
    let topics = state.backend.topics();
    let topic = set_sticky(&*topics, &current, TopicId::new(id), body.sticky)
        .await
        .map_err(flag_error)?;
    topic_response(&state, &topic).await
}

pub async fn set_off_front_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<SetOffFrontRequest>,
) -> Result<Json<TopicResponse>, (StatusCode, Json<ErrorResponse>)> {
    let topics = state.backend.topics();
    let topic = set_off_front(&*topics, &current, TopicId::new(id), body.off_front)
        .await
        .map_err(flag_error)?;
    topic_response(&state, &topic).await
}

pub async fn set_resolved_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<SetResolvedRequest>,
) -> Result<Json<TopicResponse>, (StatusCode, Json<ErrorResponse>)> {
    let topics = state.backend.topics();
    let topic = set_resolved(&*topics, &current, TopicId::new(id), body.resolved)
        .await
        .map_err(flag_error)?;
    topic_response(&state, &topic).await
}

pub async fn edit_comment_handler(
    State(state): State<AppState>,
    Path((_topic_id, id)): Path<(uuid::Uuid, uuid::Uuid)>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<EditCommentRequest>,
) -> Result<Json<CommentResponse>, (StatusCode, Json<ErrorResponse>)> {
    let comment_body = Body::parse(&body.body)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid body"))?;
    let comments = state.backend.comments();
    let versions = state.backend.versions();
    let comment = edit_comment(
        &*comments,
        &*versions,
        &current,
        CommentId::new(id),
        comment_body,
        domain::VersionId::new(uuid::Uuid::new_v4()),
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(edit_error)?;
    Ok(Json(comment_response(&state, &comment).await?))
}
