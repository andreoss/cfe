use crate::*;

impl ApiClient {
    pub async fn register(&self, body: &RegisterBody) -> Result<Session, ClientError> {
        session_of(self.post("/api/register", body, None).await?).await
    }

    pub async fn sign_in(&self, username: &str, password: &str) -> Result<Session, ClientError> {
        let body = SignInBody {
            username: username.to_owned(),
            password: password.to_owned(),
        };
        session_of(self.post("/api/sign-in", &body, None).await?).await
    }

    pub async fn sign_out(&self, session: &str) -> Result<Option<String>, ClientError> {
        let response = self
            .post("/api/sign-out", &Nothing {}, Some(session))
            .await?;
        Ok(response
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter_map(|value| value.to_str().ok())
            .find(|raw| raw.starts_with(&format!("{SESSION_COOKIE}=")))
            .map(|raw| raw.to_owned()))
    }
}
