use crate::*;

impl ApiClient {
    pub async fn topic_history(&self, id: &str) -> Result<Vec<Version>, ClientError> {
        self.get(&format!("/api/topics/{}/history", encode_path(id)), None)
            .await
    }

    pub async fn comment_history(
        &self,
        topic_id: &str,
        id: &str,
    ) -> Result<Vec<Version>, ClientError> {
        let path = format!(
            "/api/topics/{}/comments/{}/history",
            encode_path(topic_id),
            encode_path(id)
        );
        self.get(&path, None).await
    }

    pub async fn topic_difference(
        &self,
        id: &str,
        version_id: &str,
    ) -> Result<Vec<Change>, ClientError> {
        let path = format!(
            "/api/topics/{}/history/{}",
            encode_path(id),
            encode_path(version_id)
        );
        self.get(&path, None).await
    }
}
