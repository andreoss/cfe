use crate::*;

impl ApiClient {
    pub async fn images(&self, id: &str) -> Result<Vec<Image>, ClientError> {
        self.get(&format!("/api/topics/{}/images", encode_path(id)), None)
            .await
    }

    pub async fn image(
        &self,
        topic_id: &str,
        image_id: &str,
    ) -> Result<Option<Picture>, ClientError> {
        let path = format!(
            "/api/topics/{}/images/{}",
            encode_path(topic_id),
            encode_path(image_id)
        );
        self.bytes(&path).await
    }

    pub async fn attach_image(
        &self,
        session: &str,
        id: &str,
        data: &str,
    ) -> Result<Image, ClientError> {
        let path = format!("/api/topics/{}/images", encode_path(id));
        json_of(self.post(&path, &ImageBody { data }, Some(session)).await?).await
    }

    pub async fn remove_image(
        &self,
        session: &str,
        topic_id: &str,
        image_id: &str,
    ) -> Result<(), ClientError> {
        let path = format!(
            "/api/topics/{}/images/{}",
            encode_path(topic_id),
            encode_path(image_id)
        );
        self.delete(&path, Some(session)).await?;
        Ok(())
    }
}
