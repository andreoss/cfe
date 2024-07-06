use crate::*;

impl ApiClient {
    pub async fn create_topic(
        &self,
        session: &str,
        slug: &str,
        body: &NewSubject,
    ) -> Result<Subject, ClientError> {
        let path = format!("/api/sections/{}/topics", encode_path(slug));
        json_of(self.post(&path, body, Some(session)).await?).await
    }

    pub async fn create_comment(
        &self,
        session: &str,
        topic_id: &str,
        body: &NewRemark,
    ) -> Result<Comment, ClientError> {
        let path = format!("/api/topics/{}/comments", encode_path(topic_id));
        json_of(self.post(&path, body, Some(session)).await?).await
    }

    pub async fn edit_topic(
        &self,
        session: &str,
        id: &str,
        body: &SubjectEdit,
    ) -> Result<Subject, ClientError> {
        let path = format!("/api/topics/{}", encode_path(id));
        json_of(self.patch(&path, body, Some(session)).await?).await
    }

    pub async fn edit_comment(
        &self,
        session: &str,
        topic_id: &str,
        id: &str,
        body: &str,
    ) -> Result<Comment, ClientError> {
        let path = format!(
            "/api/topics/{}/comments/{}",
            encode_path(topic_id),
            encode_path(id)
        );
        json_of(
            self.patch(&path, &RemarkEdit { body }, Some(session))
                .await?,
        )
        .await
    }

    pub async fn delete_topic(
        &self,
        session: &str,
        id: &str,
        body: &Removal,
    ) -> Result<Subject, ClientError> {
        let path = format!("/api/topics/{}/delete", encode_path(id));
        json_of(self.post(&path, body, Some(session)).await?).await
    }

    pub async fn restore_topic(&self, session: &str, id: &str) -> Result<Subject, ClientError> {
        let path = format!("/api/topics/{}/restore", encode_path(id));
        json_of(self.post(&path, &Nothing {}, Some(session)).await?).await
    }

    pub async fn delete_comment(
        &self,
        session: &str,
        topic_id: &str,
        id: &str,
        body: &Removal,
    ) -> Result<Comment, ClientError> {
        let path = format!(
            "/api/topics/{}/comments/{}/delete",
            encode_path(topic_id),
            encode_path(id)
        );
        json_of(self.post(&path, body, Some(session)).await?).await
    }

    pub async fn restore_comment(
        &self,
        session: &str,
        topic_id: &str,
        id: &str,
    ) -> Result<Comment, ClientError> {
        let path = format!(
            "/api/topics/{}/comments/{}/restore",
            encode_path(topic_id),
            encode_path(id)
        );
        json_of(self.post(&path, &Nothing {}, Some(session)).await?).await
    }
}
