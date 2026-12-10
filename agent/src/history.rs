// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright 2026 Bogdan Shapovalov and the Fury authors

//! Read a profile's saved Chrome history without opening or changing it.

use std::collections::HashMap;
use std::{path::Path, time::Duration};

use sqlx::{
    Connection, Row,
    sqlite::{SqliteConnectOptions, SqliteConnection},
};

const LIMIT: i64 = 200;
const MAX_SCAN_ROWS: i64 = 2_000;
const CHROME_EPOCH_MICROS: i64 = 11_644_473_600_000_000;
const MAX_URL_BYTES: i64 = 4096;
const MAX_TITLE_BYTES: i64 = 512;

/// The profile's site history, with URL paths and query strings removed.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Visit {
    pub origin: String,
    pub title: String,
    pub visit_count: i64,
    /// Unix milliseconds, safe to represent as a JavaScript number.
    pub last_visit_ms: i64,
}

/// Missing history is a normal empty state. Existing files are opened read-only
/// and must resolve inside this profile before SQLite sees them.
pub async fn read(profile_dir: &Path) -> anyhow::Result<Vec<Visit>> {
    let profile_meta = match std::fs::symlink_metadata(profile_dir) {
        Ok(meta) => meta,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    if profile_meta.file_type().is_symlink() || !profile_meta.is_dir() {
        anyhow::bail!("profile history is not a regular profile directory");
    }

    let db_path = profile_dir.join("Default").join("History");
    let db_meta = match std::fs::symlink_metadata(&db_path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    if db_meta.file_type().is_symlink() || !db_meta.is_file() {
        anyhow::bail!("profile history is not a regular file");
    }

    let root = std::fs::canonicalize(profile_dir)?;
    let database = std::fs::canonicalize(&db_path)?;
    if !database.starts_with(&root) {
        anyhow::bail!("profile history resolves outside its profile directory");
    }

    let options = SqliteConnectOptions::new()
        .filename(database)
        .read_only(true)
        .create_if_missing(false)
        .busy_timeout(Duration::from_secs(2));
    let mut connection = SqliteConnection::connect_with(&options).await?;
    recent(&mut connection).await
}

async fn recent(connection: &mut SqliteConnection) -> anyhow::Result<Vec<Visit>> {
    let rows = sqlx::query(
        "SELECT substr(url, 1, ?) AS url, substr(title, 1, ?) AS title, \
         visit_count, last_visit_time FROM urls \
         WHERE (url LIKE 'http://%' OR url LIKE 'https://%') AND last_visit_time > 0 \
         ORDER BY last_visit_time DESC LIMIT ?",
    )
    .bind(MAX_URL_BYTES)
    .bind(MAX_TITLE_BYTES)
    .bind(MAX_SCAN_ROWS)
    .fetch_all(&mut *connection)
    .await?;

    let mut visits = Vec::with_capacity(LIMIT as usize);
    let mut by_origin = HashMap::with_capacity(LIMIT as usize);
    for row in rows {
        let raw_url: String = row.try_get("url")?;
        let Some(origin) = origin(&raw_url) else {
            continue;
        };
        let chrome_time: i64 = row.try_get("last_visit_time")?;
        let last_visit_ms = chrome_time.saturating_sub(CHROME_EPOCH_MICROS) / 1000;
        if !(-8_640_000_000_000_000..=8_640_000_000_000_000).contains(&last_visit_ms) {
            continue;
        }
        let title: Option<String> = row.try_get("title")?;
        let visit_count: i64 = row.try_get("visit_count")?;
        let visit_count = visit_count.max(0);
        if let Some(index) = by_origin.get(&origin).copied() {
            let existing: &mut Visit = &mut visits[index];
            existing.visit_count = existing.visit_count.saturating_add(visit_count);
            existing.last_visit_ms = existing.last_visit_ms.max(last_visit_ms);
        } else if visits.len() < LIMIT as usize {
            by_origin.insert(origin.clone(), visits.len());
            visits.push(Visit {
                origin,
                title: title.unwrap_or_default(),
                visit_count,
                last_visit_ms,
            });
        }
    }
    Ok(visits)
}

fn origin(raw: &str) -> Option<String> {
    let url = reqwest::Url::parse(raw).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    Some(format_origin(&url)?)
}

/// Accept only the canonical HTTP(S) origin returned by this module's history
/// reader. This keeps paths, credentials, queries and fragments out of the
/// destructive CDP call.
pub fn validate_origin(raw: &str) -> anyhow::Result<String> {
    let url = reqwest::Url::parse(raw).map_err(|_| anyhow::anyhow!("invalid site origin"))?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
    {
        anyhow::bail!("site cleanup accepts only a canonical HTTP or HTTPS origin");
    }
    let canonical = format_origin(&url).ok_or_else(|| anyhow::anyhow!("invalid site origin"))?;
    if raw != canonical {
        anyhow::bail!("site cleanup accepts only a canonical HTTP or HTTPS origin");
    }
    Ok(canonical)
}

fn format_origin(url: &reqwest::Url) -> Option<String> {
    let host = url.host_str()?;
    let port = url
        .port()
        .map(|port| format!(":{port}"))
        .unwrap_or_default();
    Some(format!("{}://{host}{port}", url.scheme()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chrome_time(unix_ms: i64) -> i64 {
        CHROME_EPOCH_MICROS + unix_ms * 1000
    }

    async fn database() -> SqliteConnection {
        let mut connection = SqliteConnection::connect("sqlite::memory:").await.unwrap();
        sqlx::query(
            "CREATE TABLE urls (url TEXT NOT NULL, title TEXT, visit_count INTEGER NOT NULL, last_visit_time INTEGER NOT NULL)",
        )
        .execute(&mut connection)
        .await
        .unwrap();
        connection
    }

    #[tokio::test]
    async fn returns_only_recent_http_origins_without_url_secrets() {
        let mut connection = database().await;
        for (url, title, count, time) in [
            (
                "https://user:pass@example.com:8443/account?token=private#tab",
                "Account page",
                4,
                chrome_time(1_800_000_000_000),
            ),
            (
                "http://shop.example/item/7?session=private",
                "Order details",
                2,
                chrome_time(1_700_000_000_000),
            ),
            (
                "chrome://settings/",
                "Settings",
                1,
                chrome_time(1_900_000_000_000),
            ),
            (
                "file:///C:/private.txt",
                "Private file",
                1,
                chrome_time(2_000_000_000_000),
            ),
        ] {
            sqlx::query("INSERT INTO urls VALUES (?, ?, ?, ?)")
                .bind(url)
                .bind(title)
                .bind(count)
                .bind(time)
                .execute(&mut connection)
                .await
                .unwrap();
        }

        let visits = recent(&mut connection).await.unwrap();
        assert_eq!(visits.len(), 2);
        assert_eq!(visits[0].origin, "https://example.com:8443");
        assert_eq!(visits[0].title, "Account page");
        assert_eq!(visits[0].visit_count, 4);
        assert_eq!(visits[0].last_visit_ms, 1_800_000_000_000);
        assert!(!format!("{visits:?}").contains("private"));
        assert_eq!(visits[1].origin, "http://shop.example");
    }

    #[tokio::test]
    async fn caps_results_at_the_most_recent_two_hundred_origins() {
        let mut connection = database().await;
        for index in 0..250_i64 {
            let url = format!("https://site-{index}.example/path");
            sqlx::query("INSERT INTO urls VALUES (?, ?, ?, ?)")
                .bind(url)
                .bind(format!("Page {index}"))
                .bind(index)
                .bind(chrome_time(index + 1))
                .execute(&mut connection)
                .await
                .unwrap();
        }

        let visits = recent(&mut connection).await.unwrap();
        assert_eq!(visits.len(), LIMIT as usize);
        assert_eq!(visits[0].title, "Page 249");
        assert_eq!(visits.last().unwrap().title, "Page 50");
    }

    #[tokio::test]
    async fn groups_pages_by_origin_and_sums_visit_counts() {
        let mut connection = database().await;
        for (url, title, count, time) in [
            ("https://shop.example/new", "Newest", 2_i64, 300_i64),
            ("https://shop.example/account", "Account", 4_i64, 200_i64),
            ("https://other.example/", "Other", 1_i64, 100_i64),
        ] {
            sqlx::query("INSERT INTO urls VALUES (?, ?, ?, ?)")
                .bind(url)
                .bind(title)
                .bind(count)
                .bind(chrome_time(time))
                .execute(&mut connection)
                .await
                .unwrap();
        }

        let visits = recent(&mut connection).await.unwrap();
        assert_eq!(visits.len(), 2);
        assert_eq!(visits[0].origin, "https://shop.example");
        assert_eq!(visits[0].title, "Newest");
        assert_eq!(visits[0].visit_count, 6);
        assert_eq!(visits[0].last_visit_ms, 300);
        assert_eq!(visits[1].origin, "https://other.example");
    }

    #[tokio::test]
    async fn a_missing_profile_history_is_an_empty_state() {
        let root =
            std::env::temp_dir().join(format!("pibrowse-history-{}-missing", std::process::id()));
        assert!(read(&root).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn reads_a_profile_history_database_without_modifying_it() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("pibrowse-history-{}-{nonce}", std::process::id()));
        let default = root.join("Default");
        std::fs::create_dir_all(&default).unwrap();
        let database = default.join("History");
        let options = SqliteConnectOptions::new()
            .filename(&database)
            .create_if_missing(true);
        let mut connection = SqliteConnection::connect_with(&options).await.unwrap();
        sqlx::query(
            "CREATE TABLE urls (url TEXT NOT NULL, title TEXT, visit_count INTEGER NOT NULL, last_visit_time INTEGER NOT NULL)",
        )
        .execute(&mut connection)
        .await
        .unwrap();
        sqlx::query("INSERT INTO urls VALUES (?, ?, ?, ?)")
            .bind("https://example.com/account?access_token=private")
            .bind("Account")
            .bind(3_i64)
            .bind(chrome_time(1_800_000_000_000))
            .execute(&mut connection)
            .await
            .unwrap();
        connection.close().await.unwrap();
        let before = std::fs::read(&database).unwrap();

        let visits = read(&root).await.unwrap();
        assert_eq!(visits.len(), 1);
        assert_eq!(visits[0].origin, "https://example.com");
        assert_eq!(visits[0].title, "Account");
        assert_eq!(std::fs::read(&database).unwrap(), before);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[tokio::test]
    async fn a_corrupt_history_file_is_reported_without_being_rewritten() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "pibrowse-history-{}-{nonce}-corrupt",
            std::process::id()
        ));
        let default = root.join("Default");
        std::fs::create_dir_all(&default).unwrap();
        let database = default.join("History");
        let corrupt = b"this is not a sqlite database";
        std::fs::write(&database, corrupt).unwrap();

        assert!(read(&root).await.is_err());
        assert_eq!(std::fs::read(&database).unwrap(), corrupt);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn invalid_or_non_web_urls_are_not_returned() {
        assert_eq!(origin("javascript:alert(1)"), None);
        assert_eq!(origin("not a url"), None);
        assert_eq!(
            origin("https://example.com/a?secret=1"),
            Some("https://example.com".into())
        );
    }

    #[test]
    fn cleanup_accepts_only_canonical_origins() {
        for value in [
            "https://example.com/path",
            "https://user@example.com",
            "https://example.com?token=x",
            "https://example.com#tab",
            "file:///tmp/example",
            "https://example.com:443",
        ] {
            assert!(validate_origin(value).is_err(), "accepted {value}");
        }
        assert_eq!(
            validate_origin("https://example.com").unwrap(),
            "https://example.com"
        );
        assert_eq!(
            validate_origin("http://example.com:8080").unwrap(),
            "http://example.com:8080"
        );
        assert_eq!(
            validate_origin("http://[::1]:8080").unwrap(),
            "http://[::1]:8080"
        );
    }
}
