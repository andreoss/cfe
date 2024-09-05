pub mod config;
pub mod html;
pub mod markup;
pub mod routes;
pub mod theme;
pub mod token;

use client::{
    ApiClient, Avatar, Ban, ClientError, Criteria, Paged, Profile, Subject, Topic, User,
    encode_path, find_section,
};
use config::Config;
use theme::Theme;

pub fn listening(address: &std::net::SocketAddr) -> String {
    format!("front: listening on {address}")
}

pub fn search_address(criteria: &Criteria) -> String {
    format!(
        "/search?q={}&scope={}&order={}",
        encode_path(criteria.query()),
        criteria.scope().label(),
        criteria.order().label()
    )
}

#[derive(Clone)]
pub struct App {
    client: ApiClient,
    default_theme: Theme,
    anonymous: bool,
}

impl App {
    pub fn new(config: &Config) -> Result<Self, ClientError> {
        Ok(Self {
            client: ApiClient::new(&config.server_url)?,
            default_theme: config.theme,
            anonymous: config.anonymous,
        })
    }

    pub fn anonymous(&self) -> bool {
        self.anonymous
    }

    pub fn api(&self) -> &ApiClient {
        &self.client
    }

    pub fn default_theme(&self) -> Theme {
        self.default_theme
    }

    pub fn theme_for(&self, cookie: Option<&str>) -> Theme {
        cookie.and_then(Theme::parse).unwrap_or(self.default_theme)
    }

    pub async fn section(&self, slug: &str) -> Result<Option<client::Section>, ClientError> {
        Ok(find_section(&self.client.sections().await?, slug).cloned())
    }

    pub async fn subject(
        &self,
        session: Option<&str>,
        id: &str,
    ) -> Result<Option<Subject>, ClientError> {
        absent_is_none(self.client.subject(id, session).await, &[404])
    }

    pub async fn profile(&self, username: &str) -> Result<Option<Profile>, ClientError> {
        absent_is_none(self.client.profile(username).await, &[404])
    }

    pub async fn archive_month(
        &self,
        year: i32,
        month: u8,
        page: u32,
        session: Option<&str>,
    ) -> Result<Option<Paged<Topic>>, ClientError> {
        absent_is_none(
            self.client.archive_month(year, month, page, session).await,
            &[404, 422],
        )
    }

    pub async fn describe_tag(
        &self,
        session: &str,
        name: &str,
        words: Option<&str>,
        means: Option<&str>,
    ) -> Result<(), ClientError> {
        if let Some(words) = words {
            self.client.describe_tag(session, name, words).await?;
        }
        if let Some(means) = means {
            self.client.say_means(session, name, means).await?;
        }
        Ok(())
    }

    pub async fn account(&self, session: &str) -> Option<User> {
        self.client.me(Some(session)).await.ok().flatten()
    }

    pub async fn avatar(&self, username: &str) -> Option<Avatar> {
        self.client.avatar(username).await.ok().flatten()
    }

    pub async fn sign_out(&self, session: &str) -> Option<String> {
        self.client.sign_out(session).await.ok().flatten()
    }

    pub async fn ignore_state(&self, session: &str, username: &str) -> Option<bool> {
        self.client.ignore_state(session, username).await.ok()
    }

    pub async fn ban_state(&self, session: &str, username: &str) -> Option<Ban> {
        self.client
            .ban_state(session, username)
            .await
            .ok()
            .flatten()
    }

    pub async fn remark(&self, session: &str, username: &str) -> Option<String> {
        self.client.remark(session, username).await.ok().flatten()
    }
}

fn absent_is_none<T>(
    outcome: Result<T, ClientError>,
    absent: &[u16],
) -> Result<Option<T>, ClientError> {
    match outcome {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.status().is_some_and(|code| absent.contains(&code)) => Ok(None),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Config {
        Config::from_vars(&std::collections::BTreeMap::new())
    }

    #[test]
    fn an_app_is_built_from_a_configuration() {
        let app = App::new(&config()).unwrap();
        assert_eq!(app.default_theme(), Theme::Light);
    }

    #[test]
    fn an_app_refuses_a_configuration_that_is_not_an_address() {
        let mut vars = std::collections::BTreeMap::new();
        vars.insert(
            config::SERVER_URL.to_owned(),
            "postgres://localhost/tcbs".to_owned(),
        );
        let config = Config::from_vars(&vars);
        assert!(App::new(&config).is_err());
    }

    #[test]
    fn a_cookie_chooses_the_theme_and_an_unreadable_one_does_not() {
        let app = App::new(&config()).unwrap();
        assert_eq!(app.theme_for(Some("dark")), Theme::Dark);
        assert_eq!(app.theme_for(Some("neon")), Theme::Light);
        assert_eq!(app.theme_for(Some("classic")), Theme::Light);
        assert_eq!(app.theme_for(None), Theme::Light);
    }

    #[tokio::test]
    async fn the_announcement_names_the_port_it_was_given_not_the_one_asked_for() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let bound = listener.local_addr().unwrap();
        let said = listening(&bound);
        assert!(said.contains(&bound.port().to_string()), "{said}");
        assert!(!said.ends_with(":0"), "{said}");
    }

    #[tokio::test]
    async fn the_announcement_carries_the_whole_address() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let bound = listener.local_addr().unwrap();
        assert!(listening(&bound).contains("127.0.0.1"), "{bound}");
    }
}
