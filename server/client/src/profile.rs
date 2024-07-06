use crate::*;

impl ApiClient {
    pub async fn me(&self, session: Option<&str>) -> Result<Option<User>, ClientError> {
        self.get("/api/me", session).await
    }

    pub async fn profile(&self, username: &str) -> Result<Profile, ClientError> {
        self.get(&format!("/api/users/{}", encode_path(username)), None)
            .await
    }

    pub async fn update_bio(
        &self,
        session: &str,
        bio: Option<&str>,
    ) -> Result<Profile, ClientError> {
        let body = BioBody { bio };
        let response = self.patch("/api/me/bio", &body, Some(session)).await?;
        response
            .json()
            .await
            .map_err(|e| ClientError::Detail(e.to_string()))
    }

    pub async fn change_password(
        &self,
        session: &str,
        current: &str,
        new: &str,
    ) -> Result<Option<String>, ClientError> {
        let body = ChangePasswordBody {
            current_password: current,
            new_password: new,
        };
        let response = self.post("/api/me/password", &body, Some(session)).await?;
        Ok(session_cookie_of(&response))
    }

    pub async fn request_reset(&self, email: &str) -> Result<(), ClientError> {
        let body = EmailBody { email };
        self.post("/api/password-reset", &body, None).await?;
        Ok(())
    }

    pub async fn reset_password(&self, code: &str, new_password: &str) -> Result<(), ClientError> {
        let body = ResetConfirmBody { code, new_password };
        self.post("/api/password-reset/confirm", &body, None)
            .await?;
        Ok(())
    }

    pub async fn request_email_change(
        &self,
        session: &str,
        email: &str,
    ) -> Result<(), ClientError> {
        let body = EmailBody { email };
        self.post("/api/me/email", &body, Some(session)).await?;
        Ok(())
    }

    pub async fn confirm_email(&self, code: &str) -> Result<User, ClientError> {
        let body = CodeBody { code };
        let response = self.post("/api/me/email/confirm", &body, None).await?;
        response
            .json()
            .await
            .map_err(|e| ClientError::Detail(e.to_string()))
    }

    pub async fn activate(&self, code: &str) -> Result<User, ClientError> {
        let body = CodeBody { code };
        let response = self.post("/api/activate", &body, None).await?;
        response
            .json()
            .await
            .map_err(|e| ClientError::Detail(e.to_string()))
    }

    pub async fn deregister(&self, session: &str) -> Result<Option<String>, ClientError> {
        let response = self
            .post("/api/me/deregister", &Nothing {}, Some(session))
            .await?;
        Ok(session_cookie_of(&response))
    }

    pub async fn avatar(&self, username: &str) -> Result<Option<Avatar>, ClientError> {
        let path = format!("/api/users/{}/avatar", encode_path(username));
        let found = self.bytes(&path).await?;
        Ok(found.map(|picture| Avatar {
            content_type: picture.content_type,
            bytes: picture.bytes,
        }))
    }

    pub(crate) async fn bytes(&self, path: &str) -> Result<Option<Picture>, ClientError> {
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
            .unwrap_or_else(|| "application/octet-stream".to_owned());
        let bytes = response
            .bytes()
            .await
            .map_err(|e| ClientError::Detail(e.to_string()))?
            .to_vec();
        Ok(Some(Picture {
            content_type,
            bytes,
        }))
    }
}
