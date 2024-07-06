use crate::*;

impl ApiClient {
    pub async fn tag(&self, name: &str, session: Option<&str>) -> Result<Tag, ClientError> {
        self.get(&format!("/api/tags/{}", encode_path(name)), session)
            .await
    }

    pub async fn tag_topics(
        &self,
        name: &str,
        page: u32,
        session: Option<&str>,
    ) -> Result<Paged<Topic>, ClientError> {
        self.get(
            &format!("/api/tags/{}/topics?page={}", encode_path(name), page),
            session,
        )
        .await
    }

    pub async fn follow_tag(&self, session: &str, name: &str) -> Result<(), ClientError> {
        let path = format!("/api/tags/{}/follow", encode_path(name));
        self.post(&path, &Nothing {}, Some(session)).await?;
        Ok(())
    }

    pub async fn unfollow_tag(&self, session: &str, name: &str) -> Result<(), ClientError> {
        let path = format!("/api/tags/{}/follow", encode_path(name));
        self.delete(&path, Some(session)).await?;
        Ok(())
    }

    pub async fn describe_tag(
        &self,
        session: &str,
        name: &str,
        words: &str,
    ) -> Result<Tag, ClientError> {
        let body = DescribeBody { description: words };
        let response = self
            .patch(
                &format!("/api/tags/{}", encode_path(name)),
                &body,
                Some(session),
            )
            .await?;
        response
            .json()
            .await
            .map_err(|e| ClientError::Detail(e.to_string()))
    }

    pub async fn section_feed(&self, slug: &str) -> Result<Option<Feed>, ClientError> {
        self.feed(&format!("/api/sections/{}/feed", encode_path(slug)))
            .await
    }

    pub async fn tag_feed(&self, name: &str) -> Result<Option<Feed>, ClientError> {
        self.feed(&format!("/api/tags/{}/feed", encode_path(name)))
            .await
    }

    pub async fn say_means(
        &self,
        session: &str,
        name: &str,
        means: &str,
    ) -> Result<Tag, ClientError> {
        let body = MeansBody { means };
        let response = self
            .post(
                &format!("/api/tags/{}/means", encode_path(name)),
                &body,
                Some(session),
            )
            .await?;
        response
            .json()
            .await
            .map_err(|e| ClientError::Detail(e.to_string()))
    }

    async fn feed(&self, path: &str) -> Result<Option<Feed>, ClientError> {
        let response = self.send(self.http.get(self.address(path)), None).await?;
        let status = response.status().as_u16();
        if status == 404 {
            return Ok(None);
        }
        if !(200..300).contains(&status) {
            return Err(refusal(status, response).await);
        }
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .map(|value| value.to_owned())
            .unwrap_or_else(|| "application/atom+xml".to_owned());
        let body = response
            .text()
            .await
            .map_err(|e| ClientError::Detail(e.to_string()))?;
        Ok(Some(Feed { content_type, body }))
    }
}
