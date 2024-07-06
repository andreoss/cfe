use crate::*;

impl ApiClient {
    pub async fn publish(&self, session: &str, id: &str) -> Result<Subject, ClientError> {
        let path = format!("/api/topics/{}/publish", encode_path(id));
        json_of(self.post(&path, &Nothing {}, Some(session)).await?).await
    }

    pub async fn commit(&self, session: &str, id: &str) -> Result<Subject, ClientError> {
        let path = format!("/api/topics/{}/commit", encode_path(id));
        json_of(self.post(&path, &Nothing {}, Some(session)).await?).await
    }

    pub async fn uncommit(&self, session: &str, id: &str) -> Result<Subject, ClientError> {
        let path = format!("/api/topics/{}/uncommit", encode_path(id));
        json_of(self.post(&path, &Nothing {}, Some(session)).await?).await
    }

    pub async fn sticky(
        &self,
        session: &str,
        id: &str,
        pinned: bool,
    ) -> Result<Subject, ClientError> {
        let path = format!("/api/topics/{}/sticky", encode_path(id));
        json_of(
            self.post(&path, &StickyBody { sticky: pinned }, Some(session))
                .await?,
        )
        .await
    }

    pub async fn off_front(
        &self,
        session: &str,
        id: &str,
        hidden: bool,
    ) -> Result<Subject, ClientError> {
        let path = format!("/api/topics/{}/off-front", encode_path(id));
        json_of(
            self.post(&path, &OffFrontBody { off_front: hidden }, Some(session))
                .await?,
        )
        .await
    }

    pub async fn resolved(
        &self,
        session: &str,
        id: &str,
        done: bool,
    ) -> Result<Subject, ClientError> {
        let path = format!("/api/topics/{}/resolved", encode_path(id));
        json_of(
            self.post(&path, &ResolvedBody { resolved: done }, Some(session))
                .await?,
        )
        .await
    }

    pub async fn postscore(
        &self,
        session: &str,
        id: &str,
        score: i32,
    ) -> Result<Subject, ClientError> {
        let path = format!("/api/topics/{}/postscore", encode_path(id));
        json_of(
            self.post(&path, &ScoreBody { postscore: score }, Some(session))
                .await?,
        )
        .await
    }

    pub async fn move_to(
        &self,
        session: &str,
        id: &str,
        group: &str,
    ) -> Result<Subject, ClientError> {
        let path = format!("/api/topics/{}/move", encode_path(id));
        json_of(self.post(&path, &MoveBody { group }, Some(session)).await?).await
    }
}
