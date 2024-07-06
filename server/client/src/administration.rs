use crate::*;

impl ApiClient {
    pub async fn groups(&self, slug: &str) -> Result<Vec<Group>, ClientError> {
        self.get(&format!("/api/sections/{}/groups", encode_path(slug)), None)
            .await
    }

    pub async fn create_section(
        &self,
        session: &str,
        slug: &str,
        title: &str,
    ) -> Result<SectionSettings, ClientError> {
        json_of(
            self.post("/api/sections", &SectionBody { slug, title }, Some(session))
                .await?,
        )
        .await
    }

    pub async fn rename_section(
        &self,
        session: &str,
        slug: &str,
        title: &str,
    ) -> Result<SectionSettings, ClientError> {
        let path = format!("/api/sections/{}/settings", encode_path(slug));
        json_of(
            self.patch(&path, &TitleBody { title }, Some(session))
                .await?,
        )
        .await
    }

    pub async fn set_section_score(
        &self,
        session: &str,
        slug: &str,
        score: &str,
    ) -> Result<SectionSettings, ClientError> {
        let path = format!("/api/sections/{}/topics-score", encode_path(slug));
        json_of(
            self.post(
                &path,
                &SectionScoreBody {
                    topics_score: score,
                },
                Some(session),
            )
            .await?,
        )
        .await
    }

    pub async fn create_group(
        &self,
        session: &str,
        section_slug: &str,
        name: &str,
        slug: &str,
    ) -> Result<Group, ClientError> {
        let path = format!("/api/sections/{}/groups", encode_path(section_slug));
        json_of(
            self.post(&path, &GroupBody { name, slug }, Some(session))
                .await?,
        )
        .await
    }

    pub async fn rename_group(
        &self,
        session: &str,
        section_slug: &str,
        group_slug: &str,
        name: &str,
    ) -> Result<Group, ClientError> {
        let path = format!(
            "/api/sections/{}/groups/{}",
            encode_path(section_slug),
            encode_path(group_slug)
        );
        json_of(
            self.patch(&path, &TitleBody { title: name }, Some(session))
                .await?,
        )
        .await
    }

    pub async fn run_maintenance(&self, session: &str) -> Result<Maintenance, ClientError> {
        json_of(
            self.post("/api/maintenance/run", &Nothing {}, Some(session))
                .await?,
        )
        .await
    }

    pub async fn invitation_policy(&self) -> Result<InvitationPolicy, ClientError> {
        self.get("/api/invitations/policy", None).await
    }

    pub async fn invitations(
        &self,
        session: &str,
        page: u32,
    ) -> Result<Paged<Invitation>, ClientError> {
        self.get(&format!("/api/invitations?page={page}"), Some(session))
            .await
    }

    pub async fn issue_invitation(&self, session: &str) -> Result<Invitation, ClientError> {
        json_of(
            self.post("/api/invitations", &Nothing {}, Some(session))
                .await?,
        )
        .await
    }

    pub async fn address_blocks(&self, session: &str) -> Result<Vec<AddressBlock>, ClientError> {
        self.get("/api/address-blocks", Some(session)).await
    }

    pub async fn block_address(
        &self,
        session: &str,
        addr: &str,
        reason: &str,
        days: Option<u32>,
    ) -> Result<AddressBlock, ClientError> {
        let body = AddressBlockBody {
            addr,
            reason,
            days: days.map(|d| d as i64),
        };
        json_of(
            self.post("/api/address-blocks", &body, Some(session))
                .await?,
        )
        .await
    }

    pub async fn lift_address_block(&self, session: &str, addr: &str) -> Result<(), ClientError> {
        let path = format!("/api/address-blocks/{}", encode_path(addr));
        self.delete(&path, Some(session)).await?;
        Ok(())
    }
}
