use crate::*;

impl ApiClient {
    pub async fn sections(&self) -> Result<Vec<Section>, ClientError> {
        self.get("/api/sections", None).await
    }

    pub async fn topics(&self, slug: &str, page: u32) -> Result<Paged<Topic>, ClientError> {
        self.get(
            &format!("/api/sections/{}/topics?page={}", encode_path(slug), page),
            None,
        )
        .await
    }

    pub async fn subject(&self, id: &str, session: Option<&str>) -> Result<Subject, ClientError> {
        self.get(&format!("/api/topics/{}", encode_path(id)), session)
            .await
    }

    pub async fn comments(
        &self,
        id: &str,
        page: u32,
        session: Option<&str>,
    ) -> Result<Paged<Comment>, ClientError> {
        self.get(
            &format!("/api/topics/{}/comments?page={}", encode_path(id), page),
            session,
        )
        .await
    }
}
