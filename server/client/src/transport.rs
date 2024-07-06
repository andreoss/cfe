use crate::*;

impl ApiClient {
    pub fn new(base: &str) -> Result<Self, ClientError> {
        let trimmed = base.trim_end_matches('/').to_owned();
        if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
            return Err(ClientError::BadBaseUrl(base.to_owned()));
        }
        let http = reqwest::Client::builder()
            .build()
            .map_err(|e| ClientError::Transport(e.to_string()))?;
        Ok(Self {
            base: trimmed,
            http,
        })
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    pub async fn health(&self) -> Result<(), ClientError> {
        let response = self
            .send(self.http.get(self.address("/healthz")), None)
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(refusal(status, response).await);
        }
        Ok(())
    }

    pub(crate) async fn get<T: for<'de> Deserialize<'de>>(
        &self,
        path: &str,
        session: Option<&str>,
    ) -> Result<T, ClientError> {
        let response = self
            .send(self.http.get(self.address(path)), session)
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(refusal(status, response).await);
        }
        response
            .json()
            .await
            .map_err(|e| ClientError::Detail(e.to_string()))
    }

    pub(crate) async fn maybe_get<T: for<'de> Deserialize<'de>>(
        &self,
        path: &str,
        session: Option<&str>,
    ) -> Result<Option<T>, ClientError> {
        let response = self
            .send(self.http.get(self.address(path)), session)
            .await?;
        let status = response.status().as_u16();
        if status == 404 {
            return Ok(None);
        }
        if !(200..300).contains(&status) {
            return Err(refusal(status, response).await);
        }
        response
            .json()
            .await
            .map(Some)
            .map_err(|e| ClientError::Detail(e.to_string()))
    }

    pub(crate) async fn post<B: Serialize>(
        &self,
        path: &str,
        body: &B,
        session: Option<&str>,
    ) -> Result<reqwest::Response, ClientError> {
        let response = self
            .send(self.http.post(self.address(path)).json(body), session)
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(refusal(status, response).await);
        }
        Ok(response)
    }

    pub(crate) async fn put<B: Serialize>(
        &self,
        path: &str,
        body: &B,
        session: Option<&str>,
    ) -> Result<reqwest::Response, ClientError> {
        let response = self
            .send(self.http.put(self.address(path)).json(body), session)
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(refusal(status, response).await);
        }
        Ok(response)
    }

    pub(crate) async fn patch<B: Serialize>(
        &self,
        path: &str,
        body: &B,
        session: Option<&str>,
    ) -> Result<reqwest::Response, ClientError> {
        let response = self
            .send(self.http.patch(self.address(path)).json(body), session)
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(refusal(status, response).await);
        }
        Ok(response)
    }

    pub(crate) async fn delete(
        &self,
        path: &str,
        session: Option<&str>,
    ) -> Result<reqwest::Response, ClientError> {
        let response = self
            .send(self.http.delete(self.address(path)), session)
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(refusal(status, response).await);
        }
        Ok(response)
    }

    pub(crate) fn address(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    pub(crate) async fn send(
        &self,
        request: reqwest::RequestBuilder,
        session: Option<&str>,
    ) -> Result<reqwest::Response, ClientError> {
        let request = match session {
            Some(token) => request.header("cookie", format!("{SESSION_COOKIE}={token}")),
            None => request,
        };
        request
            .send()
            .await
            .map_err(|e| ClientError::Transport(e.to_string()))
    }
}
