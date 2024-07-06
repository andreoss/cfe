use super::*;

pub(super) async fn admin(State(app): State<App>, headers: HeaderMap) -> Response {
    let (guard, chrome) = opened(&app, &headers, html::ADMIN_ADDRESS).await;
    let Some(_) = session_of(&headers) else {
        return sign_in_first(&guard, html::ADMIN_ADDRESS);
    };
    let moderator = chrome.standing() == Some("moderator");
    let sections = match app.api().sections().await {
        Ok(sections) => sections,
        Err(error) => {
            return unavailable(&guard, &chrome, &error);
        }
    };
    let mut views = Vec::with_capacity(sections.len());
    for section in sections {
        let mut groups = Vec::new();
        if moderator {
            match app.api().groups(&section.slug).await {
                Ok(listed) => {
                    groups = listed
                        .into_iter()
                        .map(|group| html::GroupView {
                            slug: group.slug,
                            name: group.name,
                        })
                        .collect();
                }
                Err(error) => {
                    return unavailable(&guard, &chrome, &error);
                }
            }
        }
        views.push(html::SectionView {
            slug: section.slug,
            title: section.title,
            score: section.topics_score,
            groups,
        });
    }
    shown(
        &guard,
        &chrome,
        "Administration",
        &html::admin_page(&chrome, &views, moderator),
    )
}

#[derive(Deserialize)]
pub(super) struct SectionForm {
    token: Option<String>,
    slug: Option<String>,
    title: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct TitleForm {
    token: Option<String>,
    title: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct GroupForm {
    token: Option<String>,
    name: Option<String>,
    slug: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct NameForm {
    token: Option<String>,
    name: Option<String>,
}

pub(super) async fn make_section(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<SectionForm>,
) -> Result<Response, Response> {
    let held = guarded(&app, &headers, form.token.as_deref(), html::ADMIN_ADDRESS).await?;
    let outcome = app
        .api()
        .create_section(&held.session, text_of(&form.slug), text_of(&form.title))
        .await;
    Ok(settled(&held, "The section was not made", outcome))
}

pub(super) async fn rename_section(
    State(app): State<App>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    Form(form): Form<TitleForm>,
) -> Result<Response, Response> {
    let held = guarded(&app, &headers, form.token.as_deref(), html::ADMIN_ADDRESS).await?;
    let outcome = app
        .api()
        .rename_section(&held.session, &slug, text_of(&form.title))
        .await;
    Ok(settled(&held, "The section was not renamed", outcome))
}

pub(super) async fn set_section_score(
    State(app): State<App>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    Form(form): Form<ScoreForm>,
) -> Result<Response, Response> {
    let held = guarded(&app, &headers, form.token.as_deref(), html::ADMIN_ADDRESS).await?;
    let outcome = app
        .api()
        .set_section_score(&held.session, &slug, text_of(&form.score))
        .await;
    Ok(settled(&held, "The score was not set", outcome))
}

pub(super) async fn make_group(
    State(app): State<App>,
    Path(section): Path<String>,
    headers: HeaderMap,
    Form(form): Form<GroupForm>,
) -> Result<Response, Response> {
    let held = guarded(&app, &headers, form.token.as_deref(), html::ADMIN_ADDRESS).await?;
    let outcome = app
        .api()
        .create_group(
            &held.session,
            &section,
            text_of(&form.name),
            text_of(&form.slug),
        )
        .await;
    Ok(settled(&held, "The group was not made", outcome))
}

pub(super) async fn rename_group(
    State(app): State<App>,
    Path((section, group)): Path<(String, String)>,
    headers: HeaderMap,
    Form(form): Form<NameForm>,
) -> Result<Response, Response> {
    let held = guarded(&app, &headers, form.token.as_deref(), html::ADMIN_ADDRESS).await?;
    let outcome = app
        .api()
        .rename_group(&held.session, &section, &group, text_of(&form.name))
        .await;
    Ok(settled(&held, "The group was not renamed", outcome))
}

pub(super) async fn run_maintenance(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Response> {
    let held = guarded(&app, &headers, form.token.as_deref(), html::ADMIN_ADDRESS).await?;
    Ok(match app.api().run_maintenance(&held.session).await {
        Ok(report) => said(
            &held.guard,
            &held.chrome,
            StatusCode::OK,
            "Maintenance",
            &format!(
                "The maintenance blocked {} accounts and dropped {} others.",
                report.blocked, report.dropped
            ),
        ),
        Err(error) => refused(&held.guard, &held.chrome, "Maintenance", &error),
    })
}

pub(super) async fn admin_invitations(
    State(app): State<App>,
    Query(query): Query<PageQuery>,
    headers: HeaderMap,
) -> Response {
    let guard = Guard::new(&headers);
    let number = page_of(query.page.as_deref());
    let chrome = chrome_of(&guard, &app, &headers, html::ADMIN_INVITATIONS_ADDRESS).await;
    let Some(session) = session_of(&headers) else {
        return sign_in_first(&guard, html::ADMIN_INVITATIONS_ADDRESS);
    };
    let required = match app.api().invitation_policy().await {
        Ok(policy) => policy.required,
        Err(error) => {
            return unavailable(&guard, &chrome, &error);
        }
    };
    match app.api().invitations(&session, number).await {
        Ok(invitations) => shown(
            &guard,
            &chrome,
            "Invitations",
            &html::invitation_page(&chrome, required, &invitations),
        ),
        Err(error) => unavailable(&guard, &chrome, &error),
    }
}

pub(super) async fn issue_invitation(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Response> {
    let held = guarded(
        &app,
        &headers,
        form.token.as_deref(),
        html::ADMIN_INVITATIONS_ADDRESS,
    )
    .await?;
    let outcome = app.api().issue_invitation(&held.session).await;
    Ok(settled(&held, "The invitation was not issued", outcome))
}

pub(super) async fn admin_blocks(State(app): State<App>, headers: HeaderMap) -> Response {
    let (guard, chrome) = opened(&app, &headers, html::ADMIN_BLOCKS_ADDRESS).await;
    let Some(session) = session_of(&headers) else {
        return sign_in_first(&guard, html::ADMIN_BLOCKS_ADDRESS);
    };
    if chrome.standing() != Some("moderator") {
        return said(
            &guard,
            &chrome,
            StatusCode::OK,
            "Address blocks",
            "Only a moderator keeps the address blocks.",
        );
    }
    match app.api().address_blocks(&session).await {
        Ok(blocks) => shown(
            &guard,
            &chrome,
            "Address blocks",
            &html::block_page(&chrome, &blocks),
        ),
        Err(error) => unavailable(&guard, &chrome, &error),
    }
}

#[derive(Deserialize)]
pub(super) struct BlockForm {
    token: Option<String>,
    addr: Option<String>,
    reason: Option<String>,
    days: Option<String>,
}

pub(super) async fn put_up_block(
    State(app): State<App>,
    headers: HeaderMap,
    Form(form): Form<BlockForm>,
) -> Result<Response, Response> {
    let held = guarded(
        &app,
        &headers,
        form.token.as_deref(),
        html::ADMIN_BLOCKS_ADDRESS,
    )
    .await?;
    let days = text_of(&form.days).parse::<u32>().ok();
    let outcome = app
        .api()
        .block_address(
            &held.session,
            text_of(&form.addr),
            text_of(&form.reason),
            days,
        )
        .await;
    Ok(settled(&held, "The address was not blocked", outcome))
}

pub(super) async fn lift_block(
    State(app): State<App>,
    Path(addr): Path<String>,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Result<Response, Response> {
    let held = guarded(
        &app,
        &headers,
        form.token.as_deref(),
        html::ADMIN_BLOCKS_ADDRESS,
    )
    .await?;
    let outcome = app.api().lift_address_block(&held.session, &addr).await;
    Ok(settled(&held, "The address block was not lifted", outcome))
}
