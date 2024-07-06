use crate::*;

impl ApiClient {
    pub async fn warnings(&self, session: &str) -> Result<Vec<Warning>, ClientError> {
        self.get("/api/me/warnings", Some(session)).await
    }

    pub async fn acknowledge_warnings(&self, session: &str) -> Result<(), ClientError> {
        self.post("/api/me/warnings/acknowledge", &Nothing {}, Some(session))
            .await?;
        Ok(())
    }

    pub async fn ignore_state(&self, session: &str, username: &str) -> Result<bool, ClientError> {
        let path = format!("/api/users/{}/ignore", encode_path(username));
        let state: IgnoreState = self.get(&path, Some(session)).await?;
        Ok(state.ignored)
    }

    pub async fn ban_state(
        &self,
        session: &str,
        username: &str,
    ) -> Result<Option<Ban>, ClientError> {
        let path = format!("/api/users/{}/ban", encode_path(username));
        let state: Option<Ban> = self.maybe_get(&path, Some(session)).await?;
        Ok(state.filter(|ban| ban.banned))
    }

    pub async fn ban(
        &self,
        session: &str,
        username: &str,
        reason: &str,
        days: Option<u32>,
    ) -> Result<BanGiven, ClientError> {
        let path = format!("/api/users/{}/ban", encode_path(username));
        let body = BanBody { reason, days };
        json_of(self.post(&path, &body, Some(session)).await?).await
    }

    pub async fn lift_ban(&self, session: &str, username: &str) -> Result<(), ClientError> {
        let path = format!("/api/users/{}/ban", encode_path(username));
        self.delete(&path, Some(session)).await?;
        Ok(())
    }

    pub async fn warn(
        &self,
        session: &str,
        username: &str,
        reason: &str,
    ) -> Result<Warning, ClientError> {
        let path = format!("/api/users/{}/warn", encode_path(username));
        json_of(
            self.post(&path, &ReasonBody { reason }, Some(session))
                .await?,
        )
        .await
    }

    pub async fn promote(&self, session: &str, username: &str) -> Result<User, ClientError> {
        let path = format!("/api/users/{}/promote", encode_path(username));
        json_of(self.post(&path, &Nothing {}, Some(session)).await?).await
    }

    pub async fn set_role(
        &self,
        session: &str,
        username: &str,
        role: &str,
    ) -> Result<User, ClientError> {
        let path = format!("/api/users/{}/role", encode_path(username));
        json_of(self.post(&path, &RoleBody { role }, Some(session)).await?).await
    }

    pub async fn ignore(&self, session: &str, username: &str) -> Result<(), ClientError> {
        let path = format!("/api/users/{}/ignore", encode_path(username));
        self.post(&path, &Nothing {}, Some(session)).await?;
        Ok(())
    }

    pub async fn stop_ignoring(&self, session: &str, username: &str) -> Result<(), ClientError> {
        let path = format!("/api/users/{}/ignore", encode_path(username));
        self.delete(&path, Some(session)).await?;
        Ok(())
    }

    pub async fn remark(
        &self,
        session: &str,
        username: &str,
    ) -> Result<Option<String>, ClientError> {
        let path = format!("/api/users/{}/remark", encode_path(username));
        let remark: Option<Remark> = self.maybe_get(&path, Some(session)).await?;
        Ok(remark.and_then(|remark| remark.text))
    }

    pub async fn set_remark(
        &self,
        session: &str,
        username: &str,
        text: &str,
    ) -> Result<String, ClientError> {
        let path = format!("/api/users/{}/remark", encode_path(username));
        let body = RemarkBody { text };
        let remark: Remark = json_of(self.put(&path, &body, Some(session)).await?).await?;
        Ok(remark.text.unwrap_or_default())
    }

    pub async fn clear_remark(&self, session: &str, username: &str) -> Result<(), ClientError> {
        let path = format!("/api/users/{}/remark", encode_path(username));
        self.delete(&path, Some(session)).await?;
        Ok(())
    }

    pub async fn report_topic(
        &self,
        session: &str,
        topic: &str,
        kind: &str,
        reason: &str,
    ) -> Result<Report, ClientError> {
        let path = format!("/api/topics/{}/report", encode_path(topic));
        json_of(
            self.post(&path, &ReportBody { kind, reason }, Some(session))
                .await?,
        )
        .await
    }

    pub async fn report_comment(
        &self,
        session: &str,
        topic: &str,
        comment: &str,
        kind: &str,
        reason: &str,
    ) -> Result<Report, ClientError> {
        let path = format!(
            "/api/topics/{}/comments/{}/report",
            encode_path(topic),
            encode_path(comment)
        );
        json_of(
            self.post(&path, &ReportBody { kind, reason }, Some(session))
                .await?,
        )
        .await
    }

    pub async fn reports(&self, session: &str, page: u32) -> Result<Paged<Report>, ClientError> {
        self.get(&format!("/api/reports?page={page}"), Some(session))
            .await
    }

    pub async fn close_report(&self, session: &str, id: &str) -> Result<Report, ClientError> {
        let path = format!("/api/reports/{}/close", encode_path(id));
        json_of(self.post(&path, &Nothing {}, Some(session)).await?).await
    }
}
