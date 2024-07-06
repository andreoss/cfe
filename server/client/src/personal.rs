use crate::*;

impl ApiClient {
    pub async fn bookmarks(&self, session: &str, page: u32) -> Result<Paged<Topic>, ClientError> {
        self.get(&format!("/api/bookmarks?page={page}"), Some(session))
            .await
    }

    pub async fn watched(&self, session: &str, page: u32) -> Result<Paged<Topic>, ClientError> {
        self.get(&format!("/api/watched?page={page}"), Some(session))
            .await
    }

    pub async fn followed_tags(&self, session: &str) -> Result<Vec<String>, ClientError> {
        self.get("/api/followed-tags", Some(session)).await
    }

    pub async fn notifications(
        &self,
        session: &str,
        page: u32,
    ) -> Result<Paged<Notification>, ClientError> {
        self.get(&format!("/api/notifications?page={page}"), Some(session))
            .await
    }

    pub async fn unread_count(&self, session: &str) -> Result<UnreadCount, ClientError> {
        self.get("/api/notifications/unread-count", Some(session))
            .await
    }

    pub async fn mark_read(&self, session: &str, id: &str) -> Result<(), ClientError> {
        let path = format!("/api/notifications/{}/read", encode_path(id));
        self.post(&path, &Nothing {}, Some(session)).await?;
        Ok(())
    }
}
