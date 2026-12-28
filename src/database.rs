//! Lets you configure the database in `.env` the Laravel PHP way.
//!
//! Laravel for Rust reads `DATABASE_URL` and compiles one database driver, picked by a Cargo
//! feature. Laravel PHP developers write `DB_HOST`, `DB_DATABASE`, ... instead. This module reads
//! those keys, writes the matching `DATABASE_URL` into `.env` and turns on the matching
//! `database-*` feature of `laravel-rust` in `Cargo.toml`.

use std::collections::HashMap;

use anyhow::{Context, Result, bail};
use toml_edit::{Array, DocumentMut, InlineTable, Item, Value};

use crate::generated;

/// The database drivers Laravel for Rust can compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Driver {
    MySql,
    Postgres,
    Sqlite,
}

impl Driver {
    /// Accepts the names Laravel PHP uses for `DB_CONNECTION`, plus the Laravel for Rust ones.
    pub fn from_connection(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "mysql" | "mariadb" => Some(Self::MySql),
            "pgsql" | "postgres" | "postgresql" => Some(Self::Postgres),
            "sqlite" => Some(Self::Sqlite),
            _ => None,
        }
    }

    pub fn feature(self) -> &'static str {
        match self {
            Self::MySql => "database-mysql",
            Self::Postgres => "database-postgres",
            Self::Sqlite => "database-sqlite",
        }
    }

    fn scheme(self) -> &'static str {
        match self {
            Self::MySql => "mysql",
            Self::Postgres => "postgres",
            Self::Sqlite => "sqlite",
        }
    }

    fn default_port(self) -> &'static str {
        match self {
            Self::MySql => "3306",
            Self::Postgres => "5432",
            Self::Sqlite => "",
        }
    }

    fn default_username(self) -> &'static str {
        match self {
            Self::Postgres => "postgres",
            _ => "root",
        }
    }
}

const FEATURES: &[&str] = &["database-mysql", "database-postgres", "database-sqlite"];
const MARKER: &str = "# Built by `cargo laravel-structure` from the DB_* values above.";

/// What the database step changes.
#[derive(Debug, Default)]
pub struct Changes {
    pub env: Option<String>,
    pub manifest: Option<String>,
    /// The new `config/database.rs`, which reads the `DB_*` values.
    pub config: Option<String>,
    /// `config/database.rs` was edited by hand: kept, with the diff the update would apply.
    pub config_kept: Option<String>,
    /// For the report, e.g. `mysql://mysqladmin:***@127.0.0.1:3306/app`.
    pub summary: Option<String>,
}

/// `config/database.rs` that reads the `DB_*` values, installed in the application.
pub const CONFIG: &str = include_str!("../templates/database.rs");

/// `config/database.rs` as `laravel new --rust` creates it.
const STOCK_CONFIG: &str = r#"use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://postgres@127.0.0.1/laravel"),
        )
        .apply_env(env);

    database
}
"#;

fn is_stock(config: &str) -> bool {
    let squash = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    squash(config) == squash(STOCK_CONFIG)
}

/// Reads `.env`, `Cargo.toml` and `config/database.rs` and returns their new contents.
/// Does nothing unless `.env` sets `DB_CONNECTION`.
///
/// With `DB_DATABASE` (or SQLite), the application reads the `DB_*` values itself through
/// `config/database.rs`, and `.env` loses its `DATABASE_URL` line. When `config/database.rs` was
/// changed by hand, the tool writes the `DATABASE_URL` line instead.
pub fn plan(env: &str, manifest: &str, config: Option<&str>) -> Result<Changes> {
    let values = parse_env(env);
    let Some(connection) = values.get("DB_CONNECTION") else {
        return Ok(Changes::default());
    };
    let Some(driver) = Driver::from_connection(connection) else {
        bail!("`.env` sets DB_CONNECTION={connection}; use mysql, mariadb, pgsql or sqlite");
    };

    let mut changes = Changes::default();
    let uses_db_keys = values.contains_key("DB_DATABASE") || driver == Driver::Sqlite;
    if uses_db_keys {
        let url = database_url(driver, &values);
        changes.summary = Some(redact(&url, values.get("DB_PASSWORD").map(String::as_str)));
        let new_env = match config {
            Some(config) if is_stock(config) => {
                changes.config = Some(generated::stamp(CONFIG));
                remove_database_url(env)
            }
            Some(config) if config.starts_with(generated::MARKER) => {
                match generated::action("config/database.rs", Some(config), CONFIG) {
                    generated::Action::Write => changes.config = Some(generated::stamp(CONFIG)),
                    generated::Action::Keep => {}
                    generated::Action::KeepEdited(diff) => changes.config_kept = Some(diff),
                }
                remove_database_url(env)
            }
            _ => set_database_url(env, &url),
        };
        if new_env != env {
            changes.env = Some(new_env);
        }
    }

    let new_manifest = set_feature(manifest, driver)?;
    if new_manifest != manifest {
        changes.manifest = Some(new_manifest);
    }
    if changes.summary.is_none() && changes.manifest.is_some() {
        changes.summary = Some(format!("driver {}", driver.scheme()));
    }
    Ok(changes)
}

/// Builds `DATABASE_URL` from the Laravel PHP keys, with Laravel PHP's defaults.
pub fn database_url(driver: Driver, values: &HashMap<String, String>) -> String {
    let get = |key: &str| values.get(key).map(String::as_str).filter(|v| !v.is_empty());
    if driver == Driver::Sqlite {
        let path = get("DB_DATABASE").unwrap_or("database/database.sqlite");
        return format!("sqlite://{path}?mode=rwc");
    }
    let host = get("DB_HOST").unwrap_or("127.0.0.1");
    let port = get("DB_PORT").unwrap_or(driver.default_port());
    let database = get("DB_DATABASE").unwrap_or("laravel");
    let username = get("DB_USERNAME").unwrap_or(driver.default_username());
    let credentials = match get("DB_PASSWORD") {
        Some(password) => format!("{}:{}", encode(username), encode(password)),
        None => encode(username),
    };
    format!("{}://{credentials}@{host}:{port}/{}", driver.scheme(), encode(database))
}

/// Percent-encodes everything but the URL's unreserved characters.
fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn redact(url: &str, password: Option<&str>) -> String {
    match password.filter(|p| !p.is_empty()) {
        Some(password) => url.replacen(&format!(":{}@", encode(password)), ":***@", 1),
        None => url.to_owned(),
    }
}

/// Reads `KEY=value` lines the way `.env` files are usually written.
pub fn parse_env(env: &str) -> HashMap<String, String> {
    let mut values = HashMap::new();
    for line in env.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line);
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        values.insert(key.trim().to_owned(), unquote(value.trim()).to_owned());
    }
    values
}

fn unquote(value: &str) -> &str {
    for quote in ['"', '\''] {
        if value.len() >= 2 && value.starts_with(quote) && value.ends_with(quote) {
            return &value[1..value.len() - 1];
        }
    }
    value
}

/// Removes `DATABASE_URL`, which would win over the `DB_*` values, and the line the tool used to
/// write above it.
fn remove_database_url(env: &str) -> String {
    let mut out: String = env
        .lines()
        .filter(|line| {
            let line = line.trim_start();
            line != MARKER
                && !line
                    .strip_prefix("DATABASE_URL")
                    .is_some_and(|rest| rest.trim_start().starts_with('='))
        })
        .collect::<Vec<_>>()
        .join("\n");
    if env.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// Replaces the `DATABASE_URL` line, or adds one after the last `DB_*` line.
fn set_database_url(env: &str, url: &str) -> String {
    let line = format!("DATABASE_URL=\"{url}\"");
    let mut lines: Vec<String> = env.lines().map(str::to_owned).collect();
    let is_key = |l: &str, key: &str| {
        l.trim_start()
            .strip_prefix(key)
            .is_some_and(|rest| rest.trim_start().starts_with('='))
    };
    if let Some(existing) = lines.iter_mut().find(|l| is_key(l, "DATABASE_URL")) {
        *existing = line;
    } else {
        let db_keys = [
            "DB_CONNECTION",
            "DB_HOST",
            "DB_PORT",
            "DB_DATABASE",
            "DB_USERNAME",
            "DB_PASSWORD",
        ];
        let after = lines
            .iter()
            .rposition(|l| db_keys.iter().any(|key| is_key(l, key)))
            .map_or(lines.len(), |i| i + 1);
        lines.splice(after..after, [MARKER.to_owned(), line]);
    }
    let mut out = lines.join("\n");
    if env.ends_with('\n') || env.is_empty() {
        out.push('\n');
    }
    out
}

/// Turns on `driver`'s feature of the `laravel-rust` dependency and turns the other drivers off.
fn set_feature(manifest: &str, driver: Driver) -> Result<String> {
    let mut doc: DocumentMut = manifest.parse().context("could not parse Cargo.toml")?;
    let deps = doc
        .get_mut("dependencies")
        .and_then(Item::as_table_like_mut)
        .context("Cargo.toml has no [dependencies]")?;
    let name = deps
        .iter()
        .find(|(key, item)| {
            *key == "laravel-rust" || item.get("package").and_then(Item::as_str) == Some("laravel-rust")
        })
        .map(|(key, _)| key.to_owned())
        .context("Cargo.toml has no `laravel-rust` dependency")?;
    let item = deps.get_mut(&name).expect("found above");

    if let Some(version) = item.as_str().map(str::to_owned) {
        let mut table = InlineTable::new();
        table.insert("version", version.into());
        *item = Item::Value(Value::InlineTable(table));
    }
    let table = item
        .as_table_like_mut()
        .context("the `laravel-rust` dependency in Cargo.toml is not a table")?;
    if table.get("features").is_none() {
        table.insert("features", Item::Value(Value::Array(Array::new())));
    }
    let features = table
        .get_mut("features")
        .and_then(Item::as_array_mut)
        .context("`laravel-rust` features in Cargo.toml is not a list")?;

    let wanted = driver.feature();
    let present = features.iter().any(|f| f.as_str() == Some(wanted));
    let others = features
        .iter()
        .any(|f| f.as_str().is_some_and(|f| f != wanted && FEATURES.contains(&f)));
    if present && !others {
        return Ok(manifest.to_owned());
    }
    let index = features
        .iter()
        .position(|f| f.as_str().is_some_and(|f| FEATURES.contains(&f)));
    match index {
        // Keep the driver where it was in the list.
        Some(index) => {
            features.replace(index, wanted);
        }
        None => features.insert(0, wanted),
    }
    features.retain(|f| f.as_str().is_none_or(|f| f == wanted || !FEATURES.contains(&f)));
    let mut seen = false;
    features.retain(|f| {
        if f.as_str() == Some(wanted) {
            let keep = !seen;
            seen = true;
            keep
        } else {
            true
        }
    });
    Ok(doc.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = "[package]\nname = \"app\"\n\n[dependencies]\nlaravel-rust = { version = \"0.4\", features = [\"database-postgres\", \"redis\"] }\nserde = \"1\"\n";

    #[test]
    fn mysql_from_laravel_keys() {
        let env = "APP_NAME=Laravel\n\nDB_CONNECTION=mysql\nDB_HOST=127.0.0.1\nDB_PORT=3306\nDB_DATABASE=example_app\nDB_USERNAME=admin\nDB_PASSWORD=Secret@5\n\nSESSION_DRIVER=database\n";
        let changes = plan(env, MANIFEST, None).unwrap();
        let new_env = changes.env.unwrap();
        assert!(new_env.contains(&format!(
            "DB_PASSWORD=Secret@5\n{MARKER}\nDATABASE_URL=\"mysql://admin:Secret%405@127.0.0.1:3306/example_app\"\n\nSESSION"
        )));
        let manifest = changes.manifest.unwrap();
        assert!(
            manifest.contains("features = [\"database-mysql\", \"redis\"]"),
            "{manifest}"
        );
        assert_eq!(
            changes.summary.as_deref(),
            Some("mysql://admin:***@127.0.0.1:3306/example_app")
        );

        // Running again changes nothing.
        let again = plan(&new_env, &manifest, None).unwrap();
        assert!(again.env.is_none() && again.manifest.is_none());
    }

    #[test]
    fn replaces_existing_url_and_defaults() {
        let env = "DB_CONNECTION=pgsql\nDB_DATABASE=shop\nDATABASE_URL=postgres://old\n";
        let changes = plan(env, MANIFEST, None).unwrap();
        assert_eq!(
            changes.env.unwrap(),
            "DB_CONNECTION=pgsql\nDB_DATABASE=shop\nDATABASE_URL=\"postgres://postgres@127.0.0.1:5432/shop\"\n"
        );
        assert!(changes.manifest.is_none());
    }

    #[test]
    fn sqlite_and_plain_version() {
        let manifest = "[package]\nname = \"app\"\n\n[dependencies]\nlaravel-rust = \"0.4\"\n";
        let changes = plan("DB_CONNECTION=sqlite\n", manifest, None).unwrap();
        assert!(
            changes
                .env
                .unwrap()
                .contains("DATABASE_URL=\"sqlite://database/database.sqlite?mode=rwc\"")
        );
        assert!(
            changes
                .manifest
                .unwrap()
                .contains("laravel-rust = { version = \"0.4\", features = [\"database-sqlite\"] }")
        );
    }

    #[test]
    fn url_only_keeps_url() {
        let env = "DB_CONNECTION=mysql\nDATABASE_URL=mysql://root@db/app\n";
        let changes = plan(env, MANIFEST, None).unwrap();
        assert!(changes.env.is_none());
        assert!(changes.manifest.unwrap().contains("database-mysql"));
    }

    #[test]
    fn stock_config_reads_db_keys() {
        let env = "DB_CONNECTION=mysql\nDATABASE_URL=postgres://postgres@127.0.0.1/laravel\nDB_HOST=127.0.0.1\nDB_DATABASE=shop\nDB_PASSWORD=p@ss\n";
        let changes = plan(env, MANIFEST, Some(STOCK_CONFIG)).unwrap();
        assert_eq!(
            changes.env.as_deref(),
            Some("DB_CONNECTION=mysql\nDB_HOST=127.0.0.1\nDB_DATABASE=shop\nDB_PASSWORD=p@ss\n")
        );
        assert_eq!(changes.config.as_deref(), Some(generated::stamp(CONFIG).as_str()));
        assert!(changes.manifest.unwrap().contains("database-mysql"));

        // Once installed, running again changes nothing.
        let again = plan(
            &changes.env.unwrap(),
            &set_feature(MANIFEST, Driver::MySql).unwrap(),
            Some(&generated::stamp(CONFIG)),
        )
        .unwrap();
        assert!(again.env.is_none() && again.manifest.is_none() && again.config.is_none());
    }

    #[test]
    fn edited_config_gets_a_url_instead() {
        let env = "DB_CONNECTION=mysql\nDB_DATABASE=shop\n";
        let changes = plan(env, MANIFEST, Some("// my own config\n")).unwrap();
        assert!(changes.config.is_none());
        assert!(
            changes
                .env
                .unwrap()
                .contains("DATABASE_URL=\"mysql://root@127.0.0.1:3306/shop\"")
        );
    }

    #[test]
    fn no_db_connection_does_nothing() {
        let changes = plan("APP_NAME=x\n", MANIFEST, None).unwrap();
        assert!(changes.env.is_none() && changes.manifest.is_none());
    }

    #[test]
    fn unknown_connection_is_an_error() {
        assert!(plan("DB_CONNECTION=oracle\n", MANIFEST, None).is_err());
    }
}
