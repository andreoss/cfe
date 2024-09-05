use super::*;

pub fn register_page(chrome: &Chrome, problem: Option<&str>) -> String {
    format!(
        concat!(
            "<h2>Register</h2>\n",
            "{problem}",
            "<form class=\"account-form\" method=\"post\" action=\"/register\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><label for=\"username\">Name</label>\n",
            "<input id=\"username\" name=\"username\" type=\"text\" required autocomplete=\"username\"></p>\n",
            "<p><label for=\"email\">Address</label>\n",
            "<input id=\"email\" name=\"email\" type=\"email\" required autocomplete=\"email\"></p>\n",
            "<p><label for=\"password\">Password</label>\n",
            "<input id=\"password\" name=\"password\" type=\"password\" required autocomplete=\"new-password\"></p>\n",
            "<p><label for=\"invitation\">Invitation</label>\n",
            "<input id=\"invitation\" name=\"invitation\" type=\"text\" autocomplete=\"off\"> ",
            "<span class=\"hint\">Only if you were given one</span></p>\n",
            "<p><button type=\"submit\">Register</button></p>\n",
            "</form>\n",
            "<p class=\"links\"><a href=\"/sign-in\">I already have an account</a></p>\n"
        ),
        problem = problem_paragraph(problem),
        token = escape(&chrome.token),
    )
}

pub fn sign_in_page(chrome: &Chrome, problem: Option<&str>) -> String {
    format!(
        concat!(
            "<h2>Sign in</h2>\n",
            "{problem}",
            "<form class=\"account-form\" method=\"post\" action=\"/sign-in\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<input type=\"hidden\" name=\"return_to\" value=\"{return_to}\">\n",
            "<p><label for=\"username\">Name</label>\n",
            "<input id=\"username\" name=\"username\" type=\"text\" required autocomplete=\"username\"></p>\n",
            "<p><label for=\"password\">Password</label>\n",
            "<input id=\"password\" name=\"password\" type=\"password\" required autocomplete=\"current-password\"></p>\n",
            "<p><button type=\"submit\">Sign in</button></p>\n",
            "</form>\n",
            "<p class=\"links\"><a href=\"/register\">I have no account yet</a></p>\n"
        ),
        problem = problem_paragraph(problem),
        token = escape(&chrome.token),
        return_to = escape(&chrome.return_to),
    )
}

pub fn profile_page(
    chrome: &Chrome,
    profile: &Profile,
    view: &ProfileView,
    problem: Option<&str>,
) -> String {
    format!(
        concat!(
            "<h2>{name}</h2>\n",
            "{picture}",
            "<p class=\"standing\">Score {score} &#183; {role}</p>\n",
            "{moderation}",
            "{bio}",
            "{form}",
        ),
        name = escape(&profile.username),
        picture = profile_picture(profile, view.has_avatar),
        score = profile.score,
        role = escape(&profile.role),
        moderation = moderation_notes(chrome, &profile.username, view),
        bio = profile_bio(profile.bio.as_deref()),
        form = bio_form(chrome, profile, view.own, problem),
    )
}

fn profile_picture(profile: &Profile, has_avatar: bool) -> String {
    if !has_avatar {
        return String::new();
    }
    format!(
        concat!(
            "<p class=\"picture\">\n",
            "<img class=\"avatar\" src=\"{name}\" alt=\"The picture of {shown}\">\n",
            "</p>\n"
        ),
        name = escape(&about(&profile.username, "/avatar")),
        shown = escape(&profile.username),
    )
}

fn profile_bio(bio: Option<&str>) -> String {
    match bio.map(str::trim).filter(|words| !words.is_empty()) {
        Some(words) => format!(
            "<div class=\"bio\"><p>{words}</p></div>\n",
            words = escape(words).replace('\n', "<br>\n")
        ),
        None => "<div class=\"bio\"><p>No words about themselves yet.</p></div>\n".to_owned(),
    }
}

fn bio_form(chrome: &Chrome, profile: &Profile, own: bool, problem: Option<&str>) -> String {
    if !own {
        return String::new();
    }
    let current = profile.bio.as_deref().unwrap_or_default();
    format!(
        concat!(
            "<h3>About you</h3>\n",
            "{problem}",
            "<form class=\"bio-form\" method=\"post\" action=\"{name}\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><label for=\"bio\">About you</label>\n",
            "<textarea id=\"bio\" name=\"bio\" rows=\"5\" cols=\"60\" maxlength=\"500\">{current}</textarea></p>\n",
            "<p><button type=\"submit\">Save</button></p>\n",
            "</form>\n"
        ),
        problem = problem_paragraph(problem),
        name = escape(&about(&profile.username, "/bio")),
        token = escape(&chrome.token),
        current = escape(current),
    )
}

pub fn password_page(chrome: &Chrome, problem: Option<&str>) -> String {
    form_page(
        "Change password",
        "/settings/password",
        &chrome.token,
        &format!(
            "{}{}",
            field(
                "current_password",
                "Current password",
                "password",
                "current-password",
                ""
            ),
            field(
                "new_password",
                "New password",
                "password",
                "new-password",
                ""
            )
        ),
        "Change password",
        problem,
    )
}

pub fn email_page(chrome: &Chrome, problem: Option<&str>) -> String {
    format!(
        concat!(
            "<h2>Change the address on file</h2>\n",
            "{problem}",
            "<form class=\"account-form\" method=\"post\" action=\"/settings/email\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "{address}",
            "<p><button type=\"submit\">Send the secret</button></p>\n",
            "</form>\n",
            "<h3>Confirm with the secret</h3>\n",
            "<form class=\"account-form\" method=\"post\" action=\"/settings/email/confirm\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "{secret}",
            "<p><button type=\"submit\">Confirm</button></p>\n",
            "</form>\n"
        ),
        problem = problem_paragraph(problem),
        token = escape(&chrome.token),
        address = field("email", "New address", "email", "email", ""),
        secret = field("code", "Secret", "text", "one-time-code", ""),
    )
}

pub fn forgot_page(chrome: &Chrome, problem: Option<&str>) -> String {
    form_page(
        "Recover a password",
        "/forgot",
        &chrome.token,
        &field("email", "Address on file", "email", "email", ""),
        "Send the secret",
        problem,
    )
}

pub fn forgot_confirm_page(chrome: &Chrome, code: &str, problem: Option<&str>) -> String {
    form_page(
        "Choose a new password",
        "/forgot/confirm",
        &chrome.token,
        &format!(
            "{}{}",
            field("code", "Secret", "text", "one-time-code", code),
            field(
                "new_password",
                "New password",
                "password",
                "new-password",
                ""
            )
        ),
        "Set the password",
        problem,
    )
}

pub fn activate_page(chrome: &Chrome, code: &str, problem: Option<&str>) -> String {
    form_page(
        "Activate an account",
        "/activate",
        &chrome.token,
        &field("code", "Secret", "text", "one-time-code", code),
        "Activate",
        problem,
    )
}

pub fn deregister_page(chrome: &Chrome, problem: Option<&str>) -> String {
    format!(
        concat!(
            "<h2>Leave the board</h2>\n",
            "{problem}",
            "<p>Your name stays on what you wrote. Your account, its session and its ",
            "picture go away.</p>\n",
            "<form class=\"account-form\" method=\"post\" action=\"/settings/deregister\">\n",
            "<input type=\"hidden\" name=\"token\" value=\"{token}\">\n",
            "<p><button type=\"submit\">Delete my account</button></p>\n",
            "</form>\n"
        ),
        problem = problem_paragraph(problem),
        token = escape(&chrome.token),
    )
}
