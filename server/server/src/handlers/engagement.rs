use super::*;

#[derive(Deserialize)]
pub struct ReactRequest {
    pub kind: String,
}

#[derive(Serialize)]
pub struct ReactionCountResponse {
    pub kind: String,
    pub count: u64,
}

#[derive(Serialize)]
pub struct ReactionsResponse {
    pub counts: Vec<ReactionCountResponse>,
    pub mine: Option<String>,
}

fn to_reactions_response(summary: ReactionSummary) -> ReactionsResponse {
    ReactionsResponse {
        counts: summary
            .counts
            .into_iter()
            .map(|(kind, count)| ReactionCountResponse {
                kind: kind.as_str().to_owned(),
                count,
            })
            .collect(),
        mine: summary.mine.map(|k| k.as_str().to_owned()),
    }
}

async fn reaction_target(
    state: &AppState,
    topic_id: uuid::Uuid,
    comment_id: Option<uuid::Uuid>,
) -> Result<(ReactionTarget, domain::UserId), (StatusCode, Json<ErrorResponse>)> {
    match comment_id {
        Some(id) => {
            let comments = state.backend.comments();
            let comment = comments
                .find_by_id(CommentId::new(id))
                .await
                .map_err(|_| storage_unavailable())?
                .ok_or_else(|| error(StatusCode::NOT_FOUND, "comment not found"))?;
            if comment.topic_id() != TopicId::new(topic_id) {
                return Err(error(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "comment in different topic",
                ));
            }
            Ok((ReactionTarget::Comment(comment.id()), comment.author_id()))
        }
        None => {
            let topics = state.backend.topics();
            let topic = topics
                .find_by_id(TopicId::new(topic_id))
                .await
                .map_err(|_| storage_unavailable())?
                .ok_or_else(|| error(StatusCode::NOT_FOUND, "topic not found"))?;
            Ok((ReactionTarget::Topic(topic.id()), topic.author_id()))
        }
    }
}

async fn reactions_for(
    state: &AppState,
    viewer: Option<&domain::User>,
    target: ReactionTarget,
) -> Result<Json<ReactionsResponse>, (StatusCode, Json<ErrorResponse>)> {
    let repo = state.backend.reactions();
    let summary = summarize_reactions(&*repo, viewer.map(|u| u.id()), target)
        .await
        .map_err(|_| storage_unavailable())?;
    Ok(Json(to_reactions_response(summary)))
}

pub async fn topic_reactions_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    OptionalUser(viewer): OptionalUser,
) -> Result<Json<ReactionsResponse>, (StatusCode, Json<ErrorResponse>)> {
    let (target, _) = reaction_target(&state, id, None).await?;
    reactions_for(&state, viewer.as_ref(), target).await
}

pub async fn react_to_topic_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<ReactRequest>,
) -> Result<Json<ReactionsResponse>, (StatusCode, Json<ErrorResponse>)> {
    let kind = domain::ReactionKind::parse(&body.kind)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "unknown reaction"))?;
    let (target, author_id) = reaction_target(&state, id, None).await?;
    let repo = state.backend.reactions();
    let users = state.backend.users();
    react(
        &*repo,
        &*users,
        author_id,
        current.id(),
        target,
        kind,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|_| storage_unavailable())?;
    reactions_for(&state, Some(&current), target).await
}

pub async fn clear_topic_reaction_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<ReactionsResponse>, (StatusCode, Json<ErrorResponse>)> {
    let (target, author_id) = reaction_target(&state, id, None).await?;
    let repo = state.backend.reactions();
    let users = state.backend.users();
    clear_reaction(&*repo, &*users, author_id, current.id(), target)
        .await
        .map_err(|_| storage_unavailable())?;
    reactions_for(&state, Some(&current), target).await
}

pub async fn comment_reactions_handler(
    State(state): State<AppState>,
    Path((topic_id, id)): Path<(uuid::Uuid, uuid::Uuid)>,
    OptionalUser(viewer): OptionalUser,
) -> Result<Json<ReactionsResponse>, (StatusCode, Json<ErrorResponse>)> {
    let (target, _) = reaction_target(&state, topic_id, Some(id)).await?;
    reactions_for(&state, viewer.as_ref(), target).await
}

pub async fn react_to_comment_handler(
    State(state): State<AppState>,
    Path((topic_id, id)): Path<(uuid::Uuid, uuid::Uuid)>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<ReactRequest>,
) -> Result<Json<ReactionsResponse>, (StatusCode, Json<ErrorResponse>)> {
    let kind = domain::ReactionKind::parse(&body.kind)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "unknown reaction"))?;
    let (target, author_id) = reaction_target(&state, topic_id, Some(id)).await?;
    let repo = state.backend.reactions();
    let users = state.backend.users();
    react(
        &*repo,
        &*users,
        author_id,
        current.id(),
        target,
        kind,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|_| storage_unavailable())?;
    reactions_for(&state, Some(&current), target).await
}

pub async fn clear_comment_reaction_handler(
    State(state): State<AppState>,
    Path((topic_id, id)): Path<(uuid::Uuid, uuid::Uuid)>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<ReactionsResponse>, (StatusCode, Json<ErrorResponse>)> {
    let (target, author_id) = reaction_target(&state, topic_id, Some(id)).await?;
    let repo = state.backend.reactions();
    let users = state.backend.users();
    clear_reaction(&*repo, &*users, author_id, current.id(), target)
        .await
        .map_err(|_| storage_unavailable())?;
    reactions_for(&state, Some(&current), target).await
}

#[derive(Deserialize)]
pub struct CreatePollRequest {
    pub question: String,
    pub options: Vec<String>,
}

#[derive(Deserialize)]
pub struct VoteRequest {
    pub option_id: String,
}

#[derive(Serialize)]
pub struct PollOptionResponse {
    pub id: String,
    pub text: String,
    pub votes: u64,
}

#[derive(Serialize)]
pub struct PollResponse {
    pub id: String,
    pub topic_id: String,
    pub question: String,
    pub options: Vec<PollOptionResponse>,
    pub mine: Option<String>,
    pub total_votes: u64,
}

fn to_poll_response(results: PollResults) -> PollResponse {
    let options: Vec<PollOptionResponse> = results
        .poll
        .options()
        .iter()
        .map(|o| PollOptionResponse {
            id: o.id().as_uuid().to_string(),
            text: o.text().as_str().to_owned(),
            votes: results
                .counts
                .iter()
                .find(|(id, _)| *id == o.id())
                .map(|(_, c)| *c)
                .unwrap_or(0),
        })
        .collect();
    PollResponse {
        id: results.poll.id().as_uuid().to_string(),
        topic_id: results.poll.topic_id().as_uuid().to_string(),
        question: results.poll.question().as_str().to_owned(),
        total_votes: options.iter().map(|o| o.votes).sum(),
        options,
        mine: results.mine.map(|id| id.as_uuid().to_string()),
    }
}

pub async fn get_poll_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    OptionalUser(viewer): OptionalUser,
) -> Result<Json<PollResponse>, (StatusCode, Json<ErrorResponse>)> {
    let polls = state.backend.polls();
    let results = poll_results(&*polls, viewer.map(|u| u.id()), TopicId::new(id))
        .await
        .map_err(|_| storage_unavailable())?
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "poll not found"))?;
    Ok(Json(to_poll_response(results)))
}

pub async fn create_poll_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<CreatePollRequest>,
) -> Result<Json<PollResponse>, (StatusCode, Json<ErrorResponse>)> {
    let question = Question::parse(&body.question)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid question"))?;
    let mut options = Vec::with_capacity(body.options.len());
    for text in &body.options {
        let parsed = Question::parse(text)
            .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid option"))?;
        options.push(PollOption::new(
            PollOptionId::new(uuid::Uuid::new_v4()),
            parsed,
        ));
    }
    let topics = state.backend.topics();
    let polls = state.backend.polls();
    create_poll(
        &*topics,
        &*polls,
        &current,
        PollId::new(uuid::Uuid::new_v4()),
        TopicId::new(id),
        question,
        options,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|e| match e {
        CreatePollError::TopicNotFound => error(StatusCode::NOT_FOUND, "topic not found"),
        CreatePollError::NotTheAuthor => error(StatusCode::FORBIDDEN, "not the author"),
        CreatePollError::AlreadyExists => error(StatusCode::CONFLICT, "poll already exists"),
        CreatePollError::Invalid(_) => {
            error(StatusCode::UNPROCESSABLE_ENTITY, "invalid option count")
        }
        CreatePollError::Storage(_) => storage_unavailable(),
    })?;
    let results = poll_results(&*polls, Some(current.id()), TopicId::new(id))
        .await
        .map_err(|_| storage_unavailable())?
        .ok_or_else(|| error(StatusCode::INTERNAL_SERVER_ERROR, "poll missing"))?;
    Ok(Json(to_poll_response(results)))
}

pub async fn vote_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<VoteRequest>,
) -> Result<Json<PollResponse>, (StatusCode, Json<ErrorResponse>)> {
    let option_id = uuid::Uuid::parse_str(&body.option_id)
        .map(PollOptionId::new)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid option id"))?;
    let polls = state.backend.polls();
    cast_vote(
        &*polls,
        &current,
        TopicId::new(id),
        option_id,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|e| match e {
        VoteError::PollNotFound => error(StatusCode::NOT_FOUND, "poll not found"),
        VoteError::UnknownOption => error(StatusCode::UNPROCESSABLE_ENTITY, "unknown option"),
        VoteError::Storage(_) => storage_unavailable(),
    })?;
    let results = poll_results(&*polls, Some(current.id()), TopicId::new(id))
        .await
        .map_err(|_| storage_unavailable())?
        .ok_or_else(|| error(StatusCode::INTERNAL_SERVER_ERROR, "poll missing"))?;
    Ok(Json(to_poll_response(results)))
}
