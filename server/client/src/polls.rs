use crate::*;

impl ApiClient {
    pub async fn poll(&self, session: Option<&str>, id: &str) -> Result<Option<Poll>, ClientError> {
        self.maybe_get(&format!("/api/topics/{}/poll", encode_path(id)), session)
            .await
    }

    pub async fn create_poll(
        &self,
        session: &str,
        id: &str,
        question: &str,
        options: &[&str],
    ) -> Result<Poll, ClientError> {
        let path = format!("/api/topics/{}/poll", encode_path(id));
        let body = PollBody {
            question,
            options: options.iter().map(|text| (*text).to_owned()).collect(),
        };
        json_of(self.post(&path, &body, Some(session)).await?).await
    }

    pub async fn vote(
        &self,
        session: &str,
        id: &str,
        option_id: &str,
    ) -> Result<Poll, ClientError> {
        let path = format!("/api/topics/{}/poll/vote", encode_path(id));
        json_of(
            self.post(&path, &VoteBody { option_id }, Some(session))
                .await?,
        )
        .await
    }

    pub async fn topic_reactions(
        &self,
        session: Option<&str>,
        id: &str,
    ) -> Result<Reactions, ClientError> {
        self.get(
            &format!("/api/topics/{}/reactions", encode_path(id)),
            session,
        )
        .await
    }

    pub async fn comment_reactions(
        &self,
        session: Option<&str>,
        topic_id: &str,
        id: &str,
    ) -> Result<Reactions, ClientError> {
        let path = format!(
            "/api/topics/{}/comments/{}/reactions",
            encode_path(topic_id),
            encode_path(id)
        );
        self.get(&path, session).await
    }

    pub async fn react_to_topic(
        &self,
        session: &str,
        id: &str,
        kind: &str,
    ) -> Result<Reactions, ClientError> {
        let path = format!("/api/topics/{}/reactions", encode_path(id));
        json_of(self.post(&path, &ReactBody { kind }, Some(session)).await?).await
    }

    pub async fn react_to_comment(
        &self,
        session: &str,
        topic_id: &str,
        id: &str,
        kind: &str,
    ) -> Result<Reactions, ClientError> {
        let path = format!(
            "/api/topics/{}/comments/{}/reactions",
            encode_path(topic_id),
            encode_path(id)
        );
        json_of(self.post(&path, &ReactBody { kind }, Some(session)).await?).await
    }

    pub async fn clear_topic_reaction(
        &self,
        session: &str,
        id: &str,
    ) -> Result<Reactions, ClientError> {
        let path = format!("/api/topics/{}/reactions", encode_path(id));
        json_of(self.delete(&path, Some(session)).await?).await
    }

    pub async fn clear_comment_reaction(
        &self,
        session: &str,
        topic_id: &str,
        id: &str,
    ) -> Result<Reactions, ClientError> {
        let path = format!(
            "/api/topics/{}/comments/{}/reactions",
            encode_path(topic_id),
            encode_path(id)
        );
        json_of(self.delete(&path, Some(session)).await?).await
    }
}
