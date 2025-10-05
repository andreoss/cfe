use super::*;

const ATOM_CONTENT_TYPE: &str = "application/atom+xml; charset=utf-8";

async fn feed_entries(
    state: &AppState,
    topics: &[domain::Topic],
) -> Result<Vec<crate::feed::FeedEntry>, (StatusCode, Json<ErrorResponse>)> {
    let users = state.backend.users();
    let mut entries = Vec::with_capacity(topics.len());
    for topic in topics {
        let author = match users.find_by_id(topic.author_id()).await {
            Ok(Some(user)) => user.username().as_str().to_owned(),
            Ok(None) => continue,
            Err(_) => return Err(storage_unavailable()),
        };
        entries.push(crate::feed::entry_from(topic, &author));
    }
    Ok(entries)
}

fn feed_response(title: &str, self_url: &str, entries: Vec<crate::feed::FeedEntry>) -> Response {
    let updated = entries
        .first()
        .map(|e| e.updated.clone())
        .unwrap_or_else(|| {
            OffsetDateTime::now_utc()
                .format(&Rfc3339)
                .unwrap_or_else(|_| String::from("1970-01-01T00:00:00Z"))
        });
    let body = crate::feed::render(title, self_url, &updated, &entries);
    ([(header::CONTENT_TYPE, ATOM_CONTENT_TYPE)], body).into_response()
}

pub async fn section_feed_handler(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Response, (StatusCode, Json<ErrorResponse>)> {
    let slug = Slug::parse(&slug)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid section slug"))?;
    let sections = state.backend.sections();
    let topics = state.backend.topics();
    let mut list = list_topics(
        &*sections,
        &*topics,
        &slug,
        feed_page(),
        app::Visibility::anonymous(),
    )
    .await
    .map_err(|e| match e {
        ListTopicsError::SectionNotFound => error(StatusCode::NOT_FOUND, "section not found"),
        ListTopicsError::Storage(_) => storage_unavailable(),
    })?;
    list.items.retain(|t| app::visible_to(t, None));
    let entries = feed_entries(&state, &list.items).await?;
    Ok(feed_response(
        slug.as_str(),
        &format!("/api/sections/{}/feed", slug.as_str()),
        entries,
    ))
}

pub async fn tag_feed_handler(
    State(state): State<AppState>,
    Path(tag): Path<String>,
) -> Result<Response, (StatusCode, Json<ErrorResponse>)> {
    let tag =
        Slug::parse(&tag).map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid tag"))?;
    let topics = state.backend.topics();
    let mut list = list_topics_by_tag(&*topics, &tag, feed_page(), app::Visibility::anonymous())
        .await
        .map_err(|_| storage_unavailable())?;
    list.items.retain(|t| app::visible_to(t, None));
    let entries = feed_entries(&state, &list.items).await?;
    Ok(feed_response(
        tag.as_str(),
        &format!("/api/tags/{}/feed", tag.as_str()),
        entries,
    ))
}

pub async fn activity_handler(
    State(state): State<AppState>,
    OptionalUser(viewer): OptionalUser,
) -> Result<Json<Vec<ContentItemResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let activity = state.backend.activity();
    let enforcement = state.backend.enforcement();
    let items = recent_activity(
        &*activity,
        &*enforcement,
        viewer.as_ref().map(|u| u.id()),
        30,
    )
    .await
    .map_err(|_| storage_unavailable())?;
    let items: Vec<ContentItem> = items
        .into_iter()
        .filter(|item| match item {
            ContentItem::Topic(topic) => app::visible_to(topic, viewer.as_ref()),
            ContentItem::Comment(_) => true,
        })
        .collect();
    let mut responses = Vec::with_capacity(items.len());
    for item in &items {
        match item {
            ContentItem::Topic(topic) => responses.push(ContentItemResponse::Topic(
                topic_response(&state, topic).await?.0,
            )),
            ContentItem::Comment(comment) => responses.push(ContentItemResponse::Comment(
                comment_response(&state, comment).await?,
            )),
        }
    }
    Ok(Json(responses))
}

pub async fn search_handler(
    State(state): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<SearchParams>,
) -> Result<Json<Vec<ContentItemResponse>>, (StatusCode, Json<ErrorResponse>)> {
    let query = domain::Query::parse(&params.q)
        .map_err(|_| error(StatusCode::UNPROCESSABLE_ENTITY, "invalid query"))?;
    let criteria = domain::Criteria::parse(query, params.scope.as_deref(), params.order.as_deref())
        .map_err(|reason| match reason {
            domain::CriteriaError::UnknownScope => {
                error(StatusCode::UNPROCESSABLE_ENTITY, "unknown scope")
            }
            domain::CriteriaError::UnknownOrder => {
                error(StatusCode::UNPROCESSABLE_ENTITY, "unknown order")
            }
        })?;
    let repo = state.backend.search();
    let hits: Vec<ContentItem> = search(&*repo, &criteria)
        .await
        .map_err(|_| storage_unavailable())?
        .into_iter()
        .filter(|hit| match hit {
            ContentItem::Topic(topic) => app::visible_to(topic, None),
            ContentItem::Comment(_) => true,
        })
        .collect();
    let mut responses = Vec::with_capacity(hits.len());
    for hit in &hits {
        match hit {
            ContentItem::Topic(topic) => responses.push(ContentItemResponse::Topic(
                topic_response(&state, topic).await?.0,
            )),
            ContentItem::Comment(comment) => responses.push(ContentItemResponse::Comment(
                comment_response(&state, comment).await?,
            )),
        }
    }
    Ok(Json(responses))
}
