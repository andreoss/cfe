use super::*;

#[derive(Deserialize)]
pub struct AttachRequest {
    pub data: String,
}

#[derive(Serialize)]
pub struct AttachmentResponse {
    pub id: String,
    pub content_type: String,
    pub uploaded_by: String,
}

fn attach_error(e: app::AttachError) -> (StatusCode, Json<ErrorResponse>) {
    match e {
        app::AttachError::TopicNotFound => error(StatusCode::NOT_FOUND, "not found"),
        app::AttachError::NotAuthorized => error(StatusCode::FORBIDDEN, "not authorized"),
        app::AttachError::TooMany => error(StatusCode::UNPROCESSABLE_ENTITY, "too many images"),
        app::AttachError::Rejected(domain::AttachmentError::Empty) => {
            error(StatusCode::UNPROCESSABLE_ENTITY, "empty image")
        }
        app::AttachError::Rejected(domain::AttachmentError::TooLarge) => {
            error(StatusCode::PAYLOAD_TOO_LARGE, "image too large")
        }
        app::AttachError::Rejected(domain::AttachmentError::UnsupportedFormat) => {
            error(StatusCode::UNSUPPORTED_MEDIA_TYPE, "unsupported image")
        }
        app::AttachError::Storage(_) => storage_unavailable(),
    }
}

async fn attachment_response(
    state: &AppState,
    attachment: &domain::Attachment,
) -> Result<AttachmentResponse, (StatusCode, Json<ErrorResponse>)> {
    let uploaded_by = match state
        .backend
        .users()
        .find_by_id(attachment.uploaded_by())
        .await
    {
        Ok(Some(user)) => user.username().as_str().to_owned(),
        Ok(None) => "unknown".to_owned(),
        Err(_) => return Err(storage_unavailable()),
    };
    Ok(AttachmentResponse {
        id: attachment.id().as_uuid().to_string(),
        content_type: attachment.format().content_type().to_owned(),
        uploaded_by,
    })
}

pub async fn attach_image_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<AttachRequest>,
) -> Result<(StatusCode, Json<AttachmentResponse>), (StatusCode, Json<ErrorResponse>)> {
    let bytes = BASE64
        .decode(body.data.as_bytes())
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid encoding"))?;
    let attachments = state.backend.attachments();
    let topics = state.backend.topics();
    let attached = attach_image(
        &*attachments,
        &*topics,
        &current,
        domain::AttachmentId::new(uuid::Uuid::new_v4()),
        TopicId::new(id),
        bytes,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(attach_error)?;
    let response = attachment_response(&state, &attached).await?;
    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn list_images_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
) -> Result<Json<Vec<AttachmentResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let attachments = state.backend.attachments();
    let found = images_on(&*attachments, TopicId::new(id))
        .await
        .map_err(attach_error)?;
    let mut out = Vec::with_capacity(found.len());
    for attachment in &found {
        out.push(attachment_response(&state, attachment).await?);
    }
    Ok(Json(out))
}

pub async fn get_image_handler(
    State(state): State<AppState>,
    Path((_topic_id, id)): Path<(uuid::Uuid, uuid::Uuid)>,
) -> Result<Response, (StatusCode, Json<ErrorResponse>)> {
    let attachments = state.backend.attachments();
    let found = image(&*attachments, domain::AttachmentId::new(id))
        .await
        .map_err(attach_error)?
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "no image"))?;
    Ok((
        [
            (header::CONTENT_TYPE, found.format().content_type()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        found.bytes().to_vec(),
    )
        .into_response())
}

pub async fn remove_image_handler(
    State(state): State<AppState>,
    Path((_topic_id, id)): Path<(uuid::Uuid, uuid::Uuid)>,
    CurrentUser(current): CurrentUser,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let attachments = state.backend.attachments();
    remove_image(&*attachments, &current, domain::AttachmentId::new(id))
        .await
        .map_err(attach_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_avatar_handler(
    State(state): State<AppState>,
    Path(username): Path<String>,
) -> Result<Response, (StatusCode, Json<ErrorResponse>)> {
    let username = Username::parse(&username)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid username"))?;
    let users = state.backend.users();
    let avatars = state.backend.avatars();
    let avatar = get_avatar(&*users, &*avatars, &username)
        .await
        .map_err(|e| match e {
            AvatarLookupError::UserNotFound => error(StatusCode::NOT_FOUND, "user not found"),
            AvatarLookupError::NoAvatar => error(StatusCode::NOT_FOUND, "no avatar"),
            AvatarLookupError::Storage(_) => storage_unavailable(),
        })?;
    Ok((
        [
            (header::CONTENT_TYPE, avatar.format().content_type()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        avatar.bytes().to_vec(),
    )
        .into_response())
}
