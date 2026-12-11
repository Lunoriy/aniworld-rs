//! AniWorld account: sign in, keep the session in memory, read the watchlist.
//!
//! The cookie jar lives only in RAM. Nothing here is written to the settings
//! store, so a restart signs the user out instead of leaving credentials on
//! disk.

use anyhow::{bail, Context, Result};
use reqwest::header::{HeaderMap, COOKIE, REFERER, SET_COOKIE};
use reqwest::Client;
use scraper::{Html, Selector};
use serde::Serialize;
use std::time::Duration;
use tokio::sync::Mutex;

const BASE: &str = "https://aniworld.to";

#[derive(Clone, Debug, Serialize)]
pub struct WatchEntry {
    pub title: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poster: Option<String>,
}

struct Session {
    client: Client,
    cookies: Vec<(String, String)>,
    email: String,
}

pub struct Account {
    session: Mutex<Option<Session>>,
}

impl Account {
    pub fn new() -> Self {
        Self {
            session: Mutex::new(None),
        }
    }

    pub async fn status(&self) -> Option<String> {
        self.session
            .lock()
            .await
            .as_ref()
            .map(|session| session.email.clone())
    }

    pub async fn logout(&self) {
        *self.session.lock().await = None;
    }

    pub async fn login(&self, user_agent: &str, email: &str, password: &str) -> Result<String> {
        let email = email.trim();
        if email.is_empty() || password.is_empty() {
            bail!("email and password are required");
        }

        let client = Client::builder()
            .user_agent(user_agent)
            .timeout(Duration::from_secs(30))
            .connect_timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .context("building the account client")?;

        let mut cookies = Vec::new();
        let page = client
            .get(format!("{BASE}/login"))
            .send()
            .await
            .context("loading the login page")?;
        collect_cookies(&mut cookies, page.headers());
        if !page.status().is_success() {
            bail!("the login page answered {}", page.status());
        }
        let html = page.text().await.context("reading the login page")?;
        let token = csrf_token(&html).context("the login page had no CSRF token")?;

        let response = client
            .post(format!("{BASE}/login"))
            .header(USER_AGENT_HEADER, user_agent)
            .header(REFERER, format!("{BASE}/login"))
            .header(COOKIE, cookie_header(&cookies))
            .form(&[
                ("_token", token.as_str()),
                ("email", email),
                ("password", password),
            ])
            .send()
            .await
            .context("sending the login form")?;
        collect_cookies(&mut cookies, response.headers());
        let status = response.status();

        if status.as_u16() == 419 {
            bail!("the login form expired, try again");
        }
        if !status.is_redirection() {
            let body = response.text().await.unwrap_or_default();
            bail!(
                "{}",
                form_error(&body).unwrap_or_else(|| format!("login answered {status}"))
            );
        }

        // A failed sign-in redirects back to the form; read the message there.
        let back = response
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_string();
        if back.contains("/login") {
            let page = client
                .get(format!("{BASE}/login"))
                .header(USER_AGENT_HEADER, user_agent)
                .header(COOKIE, cookie_header(&cookies))
                .send()
                .await
                .context("reading the login error")?;
            let body = page.text().await.unwrap_or_default();
            bail!(
                "{}",
                form_error(&body).unwrap_or_else(|| "the login was rejected".to_string())
            );
        }

        let account = client
            .get(format!("{BASE}/account"))
            .header(USER_AGENT_HEADER, user_agent)
            .header(COOKIE, cookie_header(&cookies))
            .send()
            .await
            .context("checking the new session")?;
        let status = account.status();
        let body = account.text().await.unwrap_or_default();
        if !status.is_success() || body.contains("name=\"password\"") {
            bail!("the login did not stick; check email and password");
        }

        *self.session.lock().await = Some(Session {
            client,
            cookies,
            email: email.to_string(),
        });
        Ok(email.to_string())
    }

    pub async fn watchlist(&self) -> Result<Vec<WatchEntry>> {
        let guard = self.session.lock().await;
        let session = guard.as_ref().context("not signed in")?;
        let response = session
            .client
            .get(format!("{BASE}/account/watchlist"))
            .header(COOKIE, cookie_header(&session.cookies))
            .send()
            .await
            .context("loading the watchlist")?;
        let status = response.status();
        if status.as_u16() == 302 || status.as_u16() == 401 {
            bail!("the session expired, sign in again");
        }
        if !status.is_success() {
            bail!("the watchlist answered {status}");
        }
        let html = response.text().await.context("reading the watchlist")?;
        Ok(parse_watchlist(&html))
    }
}

const USER_AGENT_HEADER: &str = "user-agent";

fn collect_cookies(jar: &mut Vec<(String, String)>, headers: &HeaderMap) {
    for value in headers.get_all(SET_COOKIE) {
        let Ok(text) = value.to_str() else { continue };
        let pair = text.split(';').next().unwrap_or("").trim();
        let Some((name, value)) = pair.split_once('=') else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        match jar.iter_mut().find(|(key, _)| key == name) {
            Some(entry) => entry.1 = value.to_string(),
            None => jar.push((name.to_string(), value.to_string())),
        }
    }
}

fn cookie_header(jar: &[(String, String)]) -> String {
    jar.iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join("; ")
}

fn csrf_token(html: &str) -> Option<String> {
    let doc = Html::parse_document(html);
    let meta = Selector::parse(r#"meta[name="csrf-token"]"#).ok()?;
    if let Some(content) = doc
        .select(&meta)
        .next()
        .and_then(|el| el.value().attr("content"))
    {
        return Some(content.to_string());
    }
    let input = Selector::parse(r#"input[name="_token"]"#).ok()?;
    doc.select(&input)
        .next()
        .and_then(|el| el.value().attr("value"))
        .map(str::to_string)
}

fn form_error(html: &str) -> Option<String> {
    let doc = Html::parse_document(html);
    for selector in [
        ".invalid-feedback",
        ".alert-danger",
        ".alert",
        "[role=alert]",
        ".error-box",
    ] {
        let Ok(selector) = Selector::parse(selector) else {
            continue;
        };
        for element in doc.select(&selector) {
            let text = clean(&element.text().collect::<Vec<_>>().join(" "));
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    None
}

fn parse_watchlist(html: &str) -> Vec<WatchEntry> {
    let doc = Html::parse_document(html);
    let Ok(links) = Selector::parse(r#"a[href^="/anime/"], a[href^="/serien/"]"#) else {
        return Vec::new();
    };
    let Ok(images) = Selector::parse("img") else {
        return Vec::new();
    };
    let mut entries: Vec<WatchEntry> = Vec::new();
    for link in doc.select(&links) {
        let Some(href) = link.value().attr("href") else {
            continue;
        };
        let url = format!("{BASE}{href}");
        if entries.iter().any(|entry| entry.url == url) {
            continue;
        }
        let title = {
            let text = clean(&link.text().collect::<Vec<_>>().join(" "));
            if text.is_empty() {
                link.value()
                    .attr("title")
                    .map(|t| clean(&t))
                    .unwrap_or_default()
            } else {
                text
            }
        };
        if title.is_empty() {
            continue;
        }
        let poster = link
            .select(&images)
            .next()
            .and_then(|img| {
                img.value()
                    .attr("data-src")
                    .or_else(|| img.value().attr("src"))
            })
            .map(|src| {
                if src.starts_with("//") {
                    format!("https:{src}")
                } else if src.starts_with('/') {
                    format!("{BASE}{src}")
                } else {
                    src.to_string()
                }
            })
            .filter(|src| !src.is_empty() && !src.contains("placeholder"));
        entries.push(WatchEntry {
            title,
            url,
            poster,
        });
        if entries.len() >= 200 {
            break;
        }
    }
    entries
}

fn clean(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::parse_watchlist;

    #[test]
    fn reads_tiles_from_a_watchlist_page() {
        let html = r#"
          <div class="tile"><a href="/anime/stream/naruto"><img src="/public/img/naruto.jpg"><h3>Naruto</h3></a></div>
          <div class="tile"><a href="/anime/stream/one-piece" title="One Piece"><img src="//cdn.example/op.webp"></a></div>
          <a href="/anime/stream/naruto">Naruto</a>
        "#;
        let entries = parse_watchlist(html);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].title, "Naruto");
        assert_eq!(entries[0].url, "https://aniworld.to/anime/stream/naruto");
        assert_eq!(
            entries[0].poster.as_deref(),
            Some("https://aniworld.to/public/img/naruto.jpg")
        );
        assert_eq!(entries[1].title, "One Piece");
        assert_eq!(entries[1].poster.as_deref(), Some("https://cdn.example/op.webp"));
    }
}
