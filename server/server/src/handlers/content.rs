use super::*;

pub async fn list_sections_handler(
    State(state): State<AppState>,
    OptionalUser(viewer): OptionalUser,
) -> Result<Json<Vec<SectionResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let repo = state.backend.sections();
    let sections = list_sections(&*repo)
        .await
        .map_err(|_| storage_unavailable())?;
    Ok(Json(
        sections
            .into_iter()
            .map(|s| SectionResponse {
                slug: s.slug().as_str().to_owned(),
                title: s.title().as_str().to_owned(),
                topics_score: s.topics_score().label(),
                may_post: viewer
                    .as_ref()
                    .map(|u| may_start_topic(&s, u))
                    .unwrap_or(false),
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct CreateSectionRequest {
    pub slug: String,
    pub title: String,
}

#[derive(Deserialize)]
pub struct RenameRequest {
    pub title: String,
}

#[derive(Deserialize)]
pub struct SectionScoreRequest {
    pub topics_score: String,
}

fn section_error(e: SectionError) -> (StatusCode, Json<ErrorResponse>) {
    match e {
        SectionError::NotAuthorized => error(StatusCode::FORBIDDEN, "not authorized"),
        SectionError::SlugTaken => error(StatusCode::CONFLICT, "slug taken"),
        SectionError::NotFound => error(StatusCode::NOT_FOUND, "section not found"),
        SectionError::Storage(_) => storage_unavailable(),
    }
}

fn configured(section: &domain::Section) -> SectionSettingsResponse {
    SectionSettingsResponse {
        slug: section.slug().as_str().to_owned(),
        title: section.title().as_str().to_owned(),
        topics_score: section.topics_score().label(),
    }
}

#[derive(Serialize)]
pub struct SectionSettingsResponse {
    pub slug: String,
    pub title: String,
    pub topics_score: String,
}

pub async fn create_section_handler(
    State(state): State<AppState>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<CreateSectionRequest>,
) -> Result<(StatusCode, Json<SectionSettingsResponse>), (StatusCode, Json<ErrorResponse>)> {
    let slug = Slug::parse(&body.slug)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid slug"))?;
    let title = Title::parse(&body.title)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid title"))?;
    let sections = state.backend.sections();
    let section = create_section(
        &*sections,
        &current,
        domain::SectionId::new(uuid::Uuid::new_v4()),
        slug,
        title,
    )
    .await
    .map_err(section_error)?;
    Ok((StatusCode::CREATED, Json(configured(&section))))
}

pub async fn rename_section_handler(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<RenameRequest>,
) -> Result<Json<SectionSettingsResponse>, (StatusCode, Json<ErrorResponse>)> {
    let slug =
        Slug::parse(&slug).map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid slug"))?;
    let title = Title::parse(&body.title)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid title"))?;
    let sections = state.backend.sections();
    let section = rename_section(&*sections, &current, &slug, title)
        .await
        .map_err(section_error)?;
    Ok(Json(configured(&section)))
}

pub async fn set_section_score_handler(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<SectionScoreRequest>,
) -> Result<Json<SectionSettingsResponse>, (StatusCode, Json<ErrorResponse>)> {
    let slug =
        Slug::parse(&slug).map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid slug"))?;
    let sections = state.backend.sections();
    let score = domain::PostScore::parse(&body.topics_score)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid topics score"))?;
    let section = set_section_score(&*sections, &current, &slug, score)
        .await
        .map_err(section_error)?;
    Ok(Json(configured(&section)))
}

pub async fn rename_group_handler(
    State(state): State<AppState>,
    Path((slug, group_slug)): Path<(String, String)>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<RenameRequest>,
) -> Result<Json<GroupResponse>, (StatusCode, Json<ErrorResponse>)> {
    let slug = Slug::parse(&slug)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid section slug"))?;
    let group_slug = Slug::parse(&group_slug)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid group slug"))?;
    let title = Title::parse(&body.title)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid name"))?;
    let sections = state.backend.sections();
    let groups = state.backend.groups();
    let group = rename_group(&*sections, &*groups, &current, &slug, &group_slug, title)
        .await
        .map_err(|e| match e {
            GroupEditError::NotAuthorized => error(StatusCode::FORBIDDEN, "not authorized"),
            GroupEditError::NotFound => error(StatusCode::NOT_FOUND, "group not found"),
            GroupEditError::Storage(_) => storage_unavailable(),
        })?;
    Ok(Json(GroupResponse {
        id: group.id().as_uuid().to_string(),
        section_slug: slug.as_str().to_owned(),
        name: group.name().as_str().to_owned(),
        slug: group.slug().as_str().to_owned(),
    }))
}

#[derive(Serialize)]
pub struct ArchiveMonthResponse {
    pub year: i32,
    pub month: u8,
    pub topics: u64,
}

pub async fn list_archive_handler(
    State(state): State<AppState>,
) -> Result<Json<Vec<ArchiveMonthResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let topics = state.backend.topics();
    let months = months_with_topics(&*topics)
        .await
        .map_err(|_| storage_unavailable())?;
    Ok(Json(
        months
            .into_iter()
            .map(|c| ArchiveMonthResponse {
                year: c.month.year,
                month: c.month.month,
                topics: c.topics,
            })
            .collect(),
    ))
}

pub async fn list_archive_month_handler(
    State(state): State<AppState>,
    Path((year, month)): Path<(i32, u8)>,
    axum::extract::Query(params): axum::extract::Query<PageParams>,
) -> Result<Json<PagedResponse<TopicResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let month = app::ArchiveMonth::new(year, month)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "no such month"))?;
    let page = to_page(&params)?;
    let topics = state.backend.topics();
    let list = topics_in_month(&*topics, month, page)
        .await
        .map_err(|_| storage_unavailable())?;
    let mut responses = Vec::with_capacity(list.items.len());
    for topic in &list.items {
        responses.push(topic_response(&state, topic).await?.0);
    }
    Ok(Json(paged(&list, responses)))
}

pub async fn restore_topic_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<TopicResponse>, (StatusCode, Json<ErrorResponse>)> {
    let topics = state.backend.topics();
    let users = state.backend.users();
    let topic = restore_topic(&*topics, &*users, &current, TopicId::new(id))
        .await
        .map_err(restore_error)?;
    Ok(Json(topic_response(&state, &topic).await?.0))
}

#[derive(Serialize)]
pub struct VersionResponse {
    pub id: String,
    pub title: Option<String>,
    pub body: String,
    pub editor: String,
    pub written_at: String,
}

#[derive(Serialize)]
pub struct ChangeResponse {
    pub kind: String,
    pub line: String,
}

async fn version_responses(
    state: &AppState,
    versions: Vec<domain::Version>,
) -> Result<Vec<VersionResponse>, (StatusCode, Json<ErrorResponse>)> {
    let users = state.backend.users();
    let mut out = Vec::with_capacity(versions.len());
    for version in &versions {
        let editor = match users.find_by_id(version.editor_id()).await {
            Ok(Some(user)) => user.username().as_str().to_owned(),
            Ok(None) => "unknown".to_owned(),
            Err(_) => return Err(storage_unavailable()),
        };
        out.push(VersionResponse {
            id: version.id().as_uuid().to_string(),
            title: version.title().map(|t| t.as_str().to_owned()),
            body: version.body().as_str().to_owned(),
            editor,
            written_at: version
                .written_at()
                .format(&Rfc3339)
                .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "bad timestamp"))?,
        });
    }
    Ok(out)
}

pub async fn topic_history_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
) -> Result<Json<Vec<VersionResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let versions = state.backend.versions();
    let topics = state.backend.topics();
    let kept = topic_history(&*versions, &*topics, TopicId::new(id))
        .await
        .map_err(history_error)?;
    Ok(Json(version_responses(&state, kept).await?))
}

pub async fn comment_history_handler(
    State(state): State<AppState>,
    Path((_topic_id, id)): Path<(uuid::Uuid, uuid::Uuid)>,
) -> Result<Json<Vec<VersionResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let versions = state.backend.versions();
    let comments = state.backend.comments();
    let kept = comment_history(&*versions, &*comments, CommentId::new(id))
        .await
        .map_err(|_| error(StatusCode::NOT_FOUND, "comment not found"))?;
    Ok(Json(version_responses(&state, kept).await?))
}

pub async fn topic_difference_handler(
    State(state): State<AppState>,
    Path((id, version_id)): Path<(uuid::Uuid, uuid::Uuid)>,
) -> Result<Json<Vec<ChangeResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let topics = state.backend.topics();
    let topic = topics
        .find_by_id(TopicId::new(id))
        .await
        .map_err(|_| storage_unavailable())?
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "topic not found"))?;
    let versions = state.backend.versions();
    let changes = what_changed(
        &*versions,
        domain::VersionId::new(version_id),
        topic.body().as_str(),
    )
    .await
    .map_err(history_error)?;
    Ok(Json(
        changes
            .into_iter()
            .map(|c| match c {
                domain::Change::Kept(line) => ChangeResponse {
                    kind: "kept".to_owned(),
                    line,
                },
                domain::Change::Removed(line) => ChangeResponse {
                    kind: "removed".to_owned(),
                    line,
                },
                domain::Change::Added(line) => ChangeResponse {
                    kind: "added".to_owned(),
                    line,
                },
            })
            .collect(),
    ))
}

pub async fn list_topics_handler(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    OptionalUser(current): OptionalUser,
    axum::extract::Query(params): axum::extract::Query<PageParams>,
) -> Result<Json<PagedResponse<TopicResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let slug = Slug::parse(&slug)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid section slug"))?;
    let page = to_page(&params)?;
    let sections = state.backend.sections();
    let topics = state.backend.topics();
    let visibility = app::Visibility::of(current.as_ref());
    let mut list = list_topics(&*sections, &*topics, &slug, page, visibility)
        .await
        .map_err(|e| match e {
            ListTopicsError::SectionNotFound => error(StatusCode::NOT_FOUND, "section not found"),
            ListTopicsError::Storage(_) => storage_unavailable(),
        })?;
    list.items.retain(|t| app::visible_to(t, current.as_ref()));
    list.items = app::order_sticky_first(std::mem::take(&mut list.items));
    let mut responses = Vec::with_capacity(list.items.len());
    for topic in &list.items {
        responses.push(topic_response(&state, topic).await?.0);
    }
    Ok(Json(paged(&list, responses)))
}

pub async fn create_topic_handler(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Author(current): Author,
    ClientIp(ip): ClientIp,
    ClientAgent(client): ClientAgent,
    Json(body): Json<CreateTopicRequest>,
) -> Result<Json<TopicResponse>, (StatusCode, Json<ErrorResponse>)> {
    let slug = Slug::parse(&slug)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid section slug"))?;
    let title = Title::parse(&body.title)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid title"))?;
    let topic_body = Body::parse(&body.body)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid body"))?;
    let tags = TagSet::parse(&body.tags)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid tags"))?;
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
    let sections = state.backend.sections();
    let topics = state.backend.topics();
    let groups = state.backend.groups();
    let group_id: Option<GroupId> = match &body.group {
        Some(group_slug) => {
            let group_slug = Slug::parse(group_slug)
                .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid group slug"))?;
            let section = sections
                .find_by_slug(&slug)
                .await
                .map_err(|_| storage_unavailable())?
                .ok_or_else(|| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid section"))?;
            let group = groups
                .find_by_slug(section.id(), &group_slug)
                .await
                .map_err(|_| storage_unavailable())?
                .ok_or_else(|| error(StatusCode::UNPROCESSABLE_ENTITY, "group not found"))?;
            Some(group.id())
        }
        None => None,
    };
    let author = current.id();
    let topic = create_topic(
        &*sections,
        &*topics,
        domain::TopicId::new(uuid::Uuid::new_v4()),
        &slug,
        &current,
        title,
        topic_body,
        tags,
        group_id,
        now,
    )
    .await
    .map_err(|e| match e {
        CreateTopicError::SectionNotFound => error(StatusCode::NOT_FOUND, "section not found"),
        CreateTopicError::Restricted => error(StatusCode::FORBIDDEN, "not allowed to post here"),
        CreateTopicError::Storage(_) => storage_unavailable(),
    })?;
    let topic = if body.draft {
        let draft = topic.with_draft(true);
        topics
            .update(&draft)
            .await
            .map_err(|_| storage_unavailable())?;
        draft
    } else {
        topic
    };
    if let Some(addr) = &ip {
        record_post(
            &*abuse,
            author,
            addr,
            client.as_ref(),
            Some(domain::PostRef::Topic(topic.id())),
            now,
        )
        .await
        .map_err(abuse_error)?;
    }
    topic_response(&state, &topic).await
}

pub async fn get_topic_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    OptionalUser(current): OptionalUser,
) -> Result<Json<TopicResponse>, (StatusCode, Json<ErrorResponse>)> {
    let topic_id = domain::TopicId::new(id);
    let topics = state.backend.topics();
    let topic = get_topic(&*topics, topic_id, app::Visibility::of(current.as_ref()))
        .await
        .map_err(|_| storage_unavailable())?
        .filter(|t| app::visible_to(t, current.as_ref()))
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "topic not found"))?;
    topic_response(&state, &topic).await
}

#[derive(Serialize)]
pub struct TagResponse {
    pub slug: String,
    pub description: Option<String>,
    pub means: Option<String>,
    pub following: bool,
}

#[derive(Deserialize)]
pub struct DescribeTagRequest {
    pub description: String,
}

#[derive(Deserialize)]
pub struct SynonymRequest {
    pub means: String,
}

fn history_error(e: app::HistoryError) -> (StatusCode, Json<ErrorResponse>) {
    match e {
        app::HistoryError::Storage(_) => storage_unavailable(),
        app::HistoryError::NotFound => error(StatusCode::NOT_FOUND, "not found"),
    }
}

fn tag_error(e: app::TagError) -> (StatusCode, Json<ErrorResponse>) {
    match e {
        app::TagError::Storage(_) => storage_unavailable(),
        app::TagError::NotAuthorized => error(StatusCode::FORBIDDEN, "not authorized"),
        app::TagError::MeansItself => {
            error(StatusCode::UNPROCESSABLE_ENTITY, "a tag cannot mean itself")
        }
    }
}

pub async fn get_tag_handler(
    State(state): State<AppState>,
    Path(tag): Path<String>,
    OptionalUser(current): OptionalUser,
) -> Result<Json<TagResponse>, (StatusCode, Json<ErrorResponse>)> {
    let slug =
        Slug::parse(&tag).map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid tag"))?;
    let tags = state.backend.tags();
    let stored = tags.find(&slug).await.map_err(|_| storage_unavailable())?;
    let following = match &current {
        Some(user) => is_following(&*tags, user, &slug)
            .await
            .map_err(|_| storage_unavailable())?,
        None => false,
    };
    Ok(Json(TagResponse {
        slug: slug.as_str().to_owned(),
        description: stored
            .as_ref()
            .and_then(|t| t.description().map(|d| d.as_str().to_owned())),
        means: stored
            .as_ref()
            .and_then(|t| t.means().map(|m| m.as_str().to_owned())),
        following,
    }))
}

pub async fn describe_tag_handler(
    State(state): State<AppState>,
    Path(tag): Path<String>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<DescribeTagRequest>,
) -> Result<Json<TagResponse>, (StatusCode, Json<ErrorResponse>)> {
    let slug =
        Slug::parse(&tag).map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid tag"))?;
    let description = domain::TagDescription::parse(&body.description)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid description"))?;
    let tags = state.backend.tags();
    let described = describe_tag(&*tags, &current, &slug, description)
        .await
        .map_err(tag_error)?;
    Ok(Json(TagResponse {
        slug: described.slug().as_str().to_owned(),
        description: described.description().map(|d| d.as_str().to_owned()),
        means: described.means().map(|m| m.as_str().to_owned()),
        following: false,
    }))
}

pub async fn synonym_handler(
    State(state): State<AppState>,
    Path(tag): Path<String>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<SynonymRequest>,
) -> Result<Json<TagResponse>, (StatusCode, Json<ErrorResponse>)> {
    let slug =
        Slug::parse(&tag).map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid tag"))?;
    let means = Slug::parse(&body.means)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid tag"))?;
    let tags = state.backend.tags();
    let synonym = make_synonym(&*tags, &current, &slug, means)
        .await
        .map_err(tag_error)?;
    Ok(Json(TagResponse {
        slug: synonym.slug().as_str().to_owned(),
        description: synonym.description().map(|d| d.as_str().to_owned()),
        means: synonym.means().map(|m| m.as_str().to_owned()),
        following: false,
    }))
}

pub async fn follow_tag_handler(
    State(state): State<AppState>,
    Path(tag): Path<String>,
    CurrentUser(current): CurrentUser,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let slug =
        Slug::parse(&tag).map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid tag"))?;
    let tags = state.backend.tags();
    follow_tag(&*tags, &current, &slug)
        .await
        .map_err(|_| storage_unavailable())?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn unfollow_tag_handler(
    State(state): State<AppState>,
    Path(tag): Path<String>,
    CurrentUser(current): CurrentUser,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let slug =
        Slug::parse(&tag).map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid tag"))?;
    let tags = state.backend.tags();
    stop_following(&*tags, &current, &slug)
        .await
        .map_err(|_| storage_unavailable())?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn followed_tags_handler(
    State(state): State<AppState>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<Vec<String>>, (StatusCode, Json<ErrorResponse>)> {
    let tags = state.backend.tags();
    Ok(Json(
        followed_tags(&*tags, &current)
            .await
            .map_err(|_| storage_unavailable())?
            .into_iter()
            .map(|s| s.as_str().to_owned())
            .collect(),
    ))
}

pub async fn list_topics_by_tag_handler(
    State(state): State<AppState>,
    Path(tag): Path<String>,
    OptionalUser(current): OptionalUser,
    axum::extract::Query(params): axum::extract::Query<PageParams>,
) -> Result<Json<PagedResponse<TopicResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let tag =
        Slug::parse(&tag).map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid tag"))?;
    let page = to_page(&params)?;
    let topics = state.backend.topics();
    let tag_repo = state.backend.tags();
    let visibility = app::Visibility::of(current.as_ref());
    let mut list = topics_for_tag(&*tag_repo, &*topics, &tag, page, visibility)
        .await
        .map_err(|_| storage_unavailable())?;
    list.items.retain(|t| app::visible_to(t, current.as_ref()));
    let mut responses = Vec::with_capacity(list.items.len());
    for topic in &list.items {
        responses.push(topic_response(&state, topic).await?.0);
    }
    Ok(Json(paged(&list, responses)))
}

#[derive(Deserialize)]
pub struct CreateGroupRequest {
    pub name: String,
    pub slug: String,
}

#[derive(Deserialize)]
pub struct MoveTopicRequest {
    pub group: String,
}

pub async fn create_group_handler(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<CreateGroupRequest>,
) -> Result<Json<GroupResponse>, (StatusCode, Json<ErrorResponse>)> {
    let slug = Slug::parse(&slug)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid section slug"))?;
    let name = Title::parse(&body.name)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid name"))?;
    let group_slug = Slug::parse(&body.slug)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid slug"))?;
    let sections = state.backend.sections();
    let groups = state.backend.groups();
    let group = create_group(
        &*sections,
        &*groups,
        domain::GroupId::new(uuid::Uuid::new_v4()),
        &slug,
        name,
        group_slug,
        &current,
        OffsetDateTime::now_utc(),
    )
    .await
    .map_err(|e| match e {
        CreateGroupError::SectionNotFound => error(StatusCode::NOT_FOUND, "section not found"),
        CreateGroupError::NotAuthorized => error(StatusCode::FORBIDDEN, "not a moderator"),
        CreateGroupError::SlugTaken => error(StatusCode::CONFLICT, "slug already used"),
        CreateGroupError::Storage(_) => storage_unavailable(),
    })?;
    Ok(Json(GroupResponse {
        id: group.id().as_uuid().to_string(),
        section_slug: slug.as_str().to_owned(),
        name: group.name().as_str().to_owned(),
        slug: group.slug().as_str().to_owned(),
    }))
}

pub async fn list_groups_handler(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<Vec<GroupResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let slug = Slug::parse(&slug)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid section slug"))?;
    let sections = state.backend.sections();
    let groups = state.backend.groups();
    let section = sections
        .find_by_slug(&slug)
        .await
        .map_err(|_| storage_unavailable())?
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "section not found"))?;
    let list = list_groups(&*groups, section.id())
        .await
        .map_err(|_| storage_unavailable())?;
    Ok(Json(
        list.into_iter()
            .map(|g| GroupResponse {
                id: g.id().as_uuid().to_string(),
                section_slug: slug.as_str().to_owned(),
                name: g.name().as_str().to_owned(),
                slug: g.slug().as_str().to_owned(),
            })
            .collect(),
    ))
}

pub async fn commit_topic_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<TopicResponse>, (StatusCode, Json<ErrorResponse>)> {
    let topics = state.backend.topics();
    let topic = commit_topic(&*topics, &current, domain::TopicId::new(id))
        .await
        .map_err(|e| match e {
            CommitTopicError::NotFound => error(StatusCode::NOT_FOUND, "topic not found"),
            CommitTopicError::NotAuthorized => error(StatusCode::FORBIDDEN, "not a moderator"),
            CommitTopicError::Storage(_) => storage_unavailable(),
        })?;
    topic_response(&state, &topic).await
}

pub async fn uncommit_topic_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
) -> Result<Json<TopicResponse>, (StatusCode, Json<ErrorResponse>)> {
    let topics = state.backend.topics();
    let topic = uncommit_topic(&*topics, &current, domain::TopicId::new(id))
        .await
        .map_err(|e| match e {
            CommitTopicError::NotFound => error(StatusCode::NOT_FOUND, "topic not found"),
            CommitTopicError::NotAuthorized => error(StatusCode::FORBIDDEN, "not a moderator"),
            CommitTopicError::Storage(_) => storage_unavailable(),
        })?;
    topic_response(&state, &topic).await
}

pub async fn move_topic_handler(
    State(state): State<AppState>,
    Path(id): Path<uuid::Uuid>,
    CurrentUser(current): CurrentUser,
    Json(body): Json<MoveTopicRequest>,
) -> Result<Json<TopicResponse>, (StatusCode, Json<ErrorResponse>)> {
    let group_slug = Slug::parse(&body.group)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid group slug"))?;
    let topics = state.backend.topics();
    let groups = state.backend.groups();
    let topic = topics
        .find_by_id(domain::TopicId::new(id))
        .await
        .map_err(|_| storage_unavailable())?
        .ok_or_else(|| error(StatusCode::NOT_FOUND, "topic not found"))?;
    let group = groups
        .find_by_slug(topic.section_id(), &group_slug)
        .await
        .map_err(|_| storage_unavailable())?
        .ok_or_else(|| error(StatusCode::UNPROCESSABLE_ENTITY, "group not found"))?;
    let topic = move_topic(
        &*topics,
        &*groups,
        &current,
        domain::TopicId::new(id),
        group.id(),
    )
    .await
    .map_err(|e| match e {
        MoveTopicError::NotFound => error(StatusCode::NOT_FOUND, "topic not found"),
        MoveTopicError::NotAuthorized => error(StatusCode::FORBIDDEN, "not a moderator"),
        MoveTopicError::GroupNotFound => error(StatusCode::UNPROCESSABLE_ENTITY, "group not found"),
        MoveTopicError::WrongSection => {
            error(StatusCode::UNPROCESSABLE_ENTITY, "group in another section")
        }
        MoveTopicError::Storage(_) => storage_unavailable(),
    })?;
    topic_response(&state, &topic).await
}
