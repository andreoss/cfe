use super::*;

pub(super) fn watch_error(e: WatchError) -> (StatusCode, Json<ErrorResponse>) {
    match e {
        WatchError::TopicNotFound => error(StatusCode::NOT_FOUND, "topic not found"),
        WatchError::Storage(_) => storage_unavailable(),
    }
}

#[derive(Serialize)]
pub struct NotificationResponse {
    pub id: String,
    pub topic_id: String,
    pub topic_title: String,
    pub comment_id: String,
    pub actor_username: String,
    pub created_at: String,
    pub read: bool,
    pub kind: String,
}

#[derive(Serialize)]
pub struct UnreadCountResponse {
    pub unread: u64,
}

async fn notification_response(
    state: &AppState,
    notification: &domain::Notification,
) -> Result<NotificationResponse, (StatusCode, Json<ErrorResponse>)> {
    let users = state.backend.users();
    let topics = state.backend.topics();
    let actor = users
        .find_by_id(notification.actor_id())
        .await
        .map_err(|_| storage_unavailable())?
        .ok_or_else(|| error(StatusCode::INTERNAL_SERVER_ERROR, "actor missing"))?;
    let topic = topics
        .find_by_id(notification.topic_id())
        .await
        .map_err(|_| storage_unavailable())?
        .ok_or_else(|| error(StatusCode::INTERNAL_SERVER_ERROR, "topic missing"))?;
    let created_at = notification
        .created_at()
        .format(&Rfc3339)
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "bad timestamp"))?;
    Ok(NotificationResponse {
        id: notification.id().as_uuid().to_string(),
        topic_id: notification.topic_id().as_uuid().to_string(),
        topic_title: topic.title().as_str().to_owned(),
        comment_id: notification.comment_id().as_uuid().to_string(),
        actor_username: actor.username().as_str().to_owned(),
        created_at,
        read: notification.is_read(),
        kind: notification.kind().as_str().to_owned(),
    })
}

pub async fn list_notifications_handler(
    State(state): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<PageParams>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<PagedResponse<NotificationResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let page = to_page(&params)?;
    let repo = state.backend.notifications();
    let list = list_notifications(&*repo, current.id(), page)
        .await
        .map_err(|_| storage_unavailable())?;
    let mut responses = Vec::with_capacity(list.items.len());
    for notification in &list.items {
        responses.push(notification_response(&state, notification).await?);
    }
    Ok(Json(paged(&list, responses)))
}

pub async fn unread_count_handler(
    State(state): State<AppState>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<UnreadCountResponse>, (StatusCode, Json<ErrorResponse>)> {
    let repo = state.backend.notifications();
    Ok(Json(UnreadCountResponse {
        unread: count_unread(&*repo, current.id())
            .await
            .map_err(|_| storage_unavailable())?,
    }))
}

pub async fn mark_notification_read_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<NotificationResponse>, (StatusCode, Json<ErrorResponse>)> {
    let repo = state.backend.notifications();
    let notification = mark_read(
        &*repo,
        current.id(),
        domain::NotificationId::new(id),
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|e| match e {
        MarkReadError::NotFound => error(StatusCode::NOT_FOUND, "notification not found"),
        MarkReadError::Storage(_) => storage_unavailable(),
    })?;
    Ok(Json(notification_response(&state, &notification).await?))
}

#[derive(Serialize)]
pub struct BookmarkStateResponse {
    pub bookmarked: bool,
}

pub async fn add_bookmark_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<BookmarkStateResponse>, (StatusCode, Json<ErrorResponse>)> {
    let topics = state.backend.topics();
    let bookmarks = state.backend.bookmarks();
    add_bookmark(
        &*topics,
        &*bookmarks,
        current.id(),
        TopicId::new(id),
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|e| match e {
        BookmarkError::TopicNotFound => error(StatusCode::NOT_FOUND, "topic not found"),
        BookmarkError::Storage(_) => storage_unavailable(),
    })?;
    Ok(Json(BookmarkStateResponse { bookmarked: true }))
}

pub async fn remove_bookmark_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<BookmarkStateResponse>, (StatusCode, Json<ErrorResponse>)> {
    let bookmarks = state.backend.bookmarks();
    remove_bookmark(&*bookmarks, current.id(), TopicId::new(id))
        .await
        .map_err(|_| storage_unavailable())?;
    Ok(Json(BookmarkStateResponse { bookmarked: false }))
}

pub async fn bookmark_state_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<BookmarkStateResponse>, (StatusCode, Json<ErrorResponse>)> {
    let bookmarks = state.backend.bookmarks();
    Ok(Json(BookmarkStateResponse {
        bookmarked: is_bookmarked(&*bookmarks, current.id(), TopicId::new(id))
            .await
            .map_err(|_| storage_unavailable())?,
    }))
}

pub async fn list_bookmarks_handler(
    State(state): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<PageParams>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<PagedResponse<TopicResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let page = to_page(&params)?;
    let bookmarks = state.backend.bookmarks();
    let mut list = list_bookmarked_topics(&*bookmarks, current.id(), page)
        .await
        .map_err(|_| storage_unavailable())?;
    list.items.retain(|t| app::visible_to(t, Some(&current)));
    let mut responses = Vec::with_capacity(list.items.len());
    for topic in &list.items {
        responses.push(topic_response(&state, topic).await?.0);
    }
    Ok(Json(paged(&list, responses)))
}

#[derive(Serialize)]
pub struct WatchStateResponse {
    pub watching: bool,
}

pub async fn watch_topic_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<WatchStateResponse>, (StatusCode, Json<ErrorResponse>)> {
    let watches = state.backend.watches();
    let topics = state.backend.topics();
    watch_topic(
        &*watches,
        &*topics,
        &current,
        TopicId::new(id),
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(watch_error)?;
    Ok(Json(WatchStateResponse { watching: true }))
}

pub async fn stop_watching_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let watches = state.backend.watches();
    stop_watching(&*watches, &current, TopicId::new(id))
        .await
        .map_err(watch_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn watch_state_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<WatchStateResponse>, (StatusCode, Json<ErrorResponse>)> {
    let watches = state.backend.watches();
    Ok(Json(WatchStateResponse {
        watching: is_watching(&*watches, current.id(), TopicId::new(id))
            .await
            .map_err(watch_error)?,
    }))
}

pub async fn list_watched_handler(
    State(state): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<PageParams>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<PagedResponse<TopicResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let page = to_page(&params)?;
    let watches = state.backend.watches();
    let mut list = list_watched(&*watches, current.id(), page)
        .await
        .map_err(watch_error)?;
    list.items.retain(|t| app::visible_to(t, Some(&current)));
    let mut responses = Vec::with_capacity(list.items.len());
    for topic in &list.items {
        responses.push(topic_response(&state, topic).await?.0);
    }
    Ok(Json(paged(&list, responses)))
}
