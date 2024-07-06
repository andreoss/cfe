use crate::markup;
use crate::theme::Theme;
use client::{
    AddressBlock, ArchiveMonth, Change, Comment, Criteria, Group, Hit, Image, Invitation,
    Notification, Order, PageInfo, Paged, Poll, Profile, Reactions, Scope, Section, Subject, Tag,
    Topic, Version,
};
use std::collections::BTreeMap;

mod account;
mod administration;
mod comments;
mod editing;
mod finding;
mod moderation;
mod personal;
mod sections;
mod shell;
mod subject;

pub use account::*;
pub use administration::*;
use comments::*;
pub use editing::*;
pub use finding::*;
pub use moderation::*;
pub use personal::*;
pub use sections::*;
pub use shell::*;
pub use subject::*;

pub const REACTIONS: [&str; 4] = ["like", "agree", "disagree", "thanks"];
pub const REPORTS_ADDRESS: &str = "/reports";
pub const ADMIN_ADDRESS: &str = "/admin";
pub const ADMIN_INVITATIONS_ADDRESS: &str = "/admin/invitations";
pub const ADMIN_BLOCKS_ADDRESS: &str = "/admin/blocks";

pub fn about_name(name: &str) -> String {
    about(name, "")
}

fn about(name: &str, tail: &str) -> String {
    format!("/u/{}{tail}", client::encode_path(name))
}

fn under(id: &str, tail: &str) -> String {
    format!("/topics/{}{tail}", client::encode_path(id))
}

fn under_remark(topic: &str, remark: &str, tail: &str) -> String {
    format!(
        "/topics/{}/comments/{}{tail}",
        client::encode_path(topic),
        client::encode_path(remark)
    )
}

fn under_picture(topic: &str, picture: &str, tail: &str) -> String {
    format!(
        "/topics/{}/images/{}{tail}",
        client::encode_path(topic),
        client::encode_path(picture)
    )
}

pub fn escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for character in raw.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

#[derive(Clone, PartialEq, Eq)]
pub struct ProfileView {
    pub own: bool,
    pub has_avatar: bool,
    pub ignored: Option<bool>,
    pub ban: Option<BanState>,
    pub moderator: bool,
    pub remark: Option<String>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct BanState {
    pub banned: bool,
    pub reason: Option<String>,
    pub until: Option<String>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct WarningView {
    pub reason: String,
    pub created_at: String,
    pub acknowledged: bool,
}

#[derive(Clone, PartialEq, Eq)]
pub struct ReportView {
    pub id: String,
    pub topic_id: String,
    pub comment_id: Option<String>,
    pub reporter: String,
    pub kind: String,
    pub reason: String,
    pub created_at: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct GroupView {
    pub slug: String,
    pub name: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct SectionView {
    pub slug: String,
    pub title: String,
    pub score: String,
    pub groups: Vec<GroupView>,
}

#[derive(Clone, Default)]
pub struct SubjectView {
    pub holding: bool,
    pub answering: bool,
    pub writer: bool,
    pub standing: Option<String>,
    pub token: String,
    pub groups: Vec<Group>,
    pub pictures: Vec<Image>,
    pub poll: Option<Poll>,
    pub reactions: Option<Reactions>,
    pub remark_reactions: BTreeMap<String, Reactions>,
}

impl SubjectView {
    fn moderator(&self) -> bool {
        self.standing.as_deref() == Some("moderator")
    }
}

#[cfg(test)]
mod tests;
