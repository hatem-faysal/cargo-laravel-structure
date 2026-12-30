//! Installs `laravel migrate:rollback`, as in Laravel PHP. Laravel for Rust's migrations only run
//! forward and it refuses a function named `down`, so a migration is rolled back by its
//! `rollback` function:
//!
//! - `app/Console/Commands/Rollback.rs`: the command.
//! - `bootstrap/rollbacks.rs`, run from `build.rs`: finds the migrations with a `rollback`
//!   function, as `laravel::db::migrations!` finds `migrate`.
//! - `bootstrap/app.rs`: `migrations!` goes in a module that allows dead code, since the
//!   framework's copy of each migration never calls `rollback`.
//! - The migrations `laravel new` writes get the `rollback` that Laravel PHP's give `down`, while
//!   they are as it wrote them.

use std::fs;
use std::path::Path;

use crate::commands::{current, declares, set};
use crate::generated::{self, Action};
use crate::plan::Plan;

const COMMAND: &str = "app/Console/Commands/Rollback.rs";
const COMMANDS_MOD: &str = "app/Console/Commands/mod.rs";
const HELPER: &str = "bootstrap/rollbacks.rs";
const BUILD: &str = "build.rs";
const APP: &str = "bootstrap/app.rs";
const MIGRATIONS: &str = "database/migrations";

const COMMAND_TEMPLATE: &str = include_str!("../templates/Rollback.rs");
const HELPER_TEMPLATE: &str = include_str!("../templates/rollbacks.rs");

const MACRO: &str = "laravel::db::migrations!(fn migrations = \"database/migrations\");";
const WRAPPED: &str = "// A migration's `rollback` function is for `laravel migrate:rollback`, not for `migrate`.
#[allow(dead_code)]
mod migration_files {
    laravel::db::migrations!(pub(super) fn migrations = \"database/migrations\");
}
use migration_files::migrations;";

const BUILD_MOD: &str = "#[path = \"bootstrap/rollbacks.rs\"]\nmod rollbacks;\n";
const BUILD_CALL: &str = "    rollbacks::generate();\n";

/// The `users` migration as `laravel new` writes it.
const STOCK_USERS: &str = r#"use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.remember_token();
            table.timestamps();
        })
        .await
}
"#;

/// The framework's table macros and the tables each creates, dropped in reverse order.
const MACROS: &[(&str, &[&str])] = &[
    ("laravel::session::table!();", &["sessions"]),
    ("laravel::cache::tables!();", &["cache_locks", "cache"]),
    (
        "laravel::queue::tables!();",
        &["job_batch_jobs", "job_batches", "failed_jobs", "jobs"],
    ),
    ("laravel::auth::tokens_table!();", &["personal_access_tokens"]),
    ("laravel::feature::table!();", &["features"]),
    (
        "laravel::workflow::tables!();",
        &[
            "workflow_attributes",
            "workflow_resumes",
            "workflow_waits",
            "workflow_steps",
            "workflow_runs",
        ],
    ),
];

/// Adds the writes that install or update `migrate:rollback`.
pub fn add(root: &Path, plan: &mut Plan) {
    let Some(commands) = current(root, plan, COMMANDS_MOD) else {
        return; // The make:* commands weren't installed, so there's no app/Console/Commands.
    };

    // Without build.rs finding the rollbacks, the command wouldn't compile, so wire it first.
    let build = current(root, plan, BUILD);
    match wire_build(build.as_deref()) {
        Some(updated) if build.as_deref() != Some(updated.as_str()) => set(plan, BUILD, &updated),
        Some(_) => {}
        None => {
            plan.warnings.push(format!(
                "{BUILD} has no `fn main() {{` line; migrate:rollback was not installed"
            ));
            return;
        }
    }

    for (rel, template) in [(HELPER, HELPER_TEMPLATE), (COMMAND, COMMAND_TEMPLATE)] {
        match generated::action(rel, current(root, plan, rel).as_deref(), template) {
            Action::Write => set(plan, rel, &generated::stamp(template)),
            Action::Keep => {}
            Action::KeepEdited(diff) => plan.kept.push((rel.to_owned(), diff)),
        }
    }
    if !declares(&commands, "rollback") {
        set(
            plan,
            COMMANDS_MOD,
            &format!("{commands}#[path = \"Rollback.rs\"]\nmod rollback;\n"),
        );
    }

    if let Some(app) = current(root, plan, APP)
        && let Some(updated) = wrap_macro(&app)
    {
        set(plan, APP, &updated);
    }

    for (rel, contents) in migrations(root) {
        if let Some(updated) = with_rollback(&contents) {
            set(plan, &rel, &updated);
        }
    }
}

/// `build.rs` running `bootstrap/rollbacks.rs`, or `None` when it has no `fn main() {` to call it from.
fn wire_build(build: Option<&str>) -> Option<String> {
    let Some(build) = build else {
        return Some(format!("{BUILD_MOD}\nfn main() {{\n{BUILD_CALL}}}\n"));
    };
    if declares(build, "rollbacks") {
        return Some(build.to_owned());
    }
    if build.matches("fn main() {\n").count() != 1 {
        return None;
    }
    let called = build.replacen("fn main() {\n", &format!("fn main() {{\n{BUILD_CALL}"), 1);
    Some(format!("{BUILD_MOD}\n{called}"))
}

/// `app.rs` with `migrations!` in a module that allows dead code, if it isn't yet.
fn wrap_macro(app: &str) -> Option<String> {
    let line = app.lines().find(|line| line.trim() == MACRO)?;
    Some(app.replacen(line, WRAPPED, 1))
}

/// The migrations, as `(path, contents)`.
fn migrations(root: &Path) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = fs::read_dir(root.join(MIGRATIONS))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            if !name.ends_with(".rs") || name.starts_with('.') {
                return None;
            }
            let contents = fs::read_to_string(entry.path()).ok()?;
            Some((format!("{MIGRATIONS}/{name}"), contents))
        })
        .collect();
    files.sort();
    files
}

/// A migration that `laravel new` wrote, with the `rollback` Laravel PHP gives it as `down`.
/// `None` for any other migration, including one you changed.
fn with_rollback(contents: &str) -> Option<String> {
    if contents == STOCK_USERS {
        return Some(format!("{contents}{}", rollback(&["users"], "Transaction<'_>")));
    }
    let line = contents.trim();
    let (_, tables) = MACROS.iter().find(|(call, _)| *call == line)?;
    Some(format!("{line}\n{}", rollback(tables, "laravel::db::Transaction<'_>")))
}

fn rollback(tables: &[&str], transaction: &str) -> String {
    let drops: Vec<String> = tables
        .iter()
        .map(|table| format!("tx.schema().drop_if_exists(\"{table}\").await"))
        .collect();
    format!(
        "\npub async fn rollback(tx: &mut {transaction}) -> laravel::Result<()> {{\n    {}\n}}\n",
        drops.join("?;\n    ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wires_build_rs_once() {
        let stock = "fn main() {\n    println!(\"cargo::rerun-if-changed=database/migrations\");\n}\n";
        let wired = wire_build(Some(stock)).unwrap();
        assert_eq!(
            wired,
            "#[path = \"bootstrap/rollbacks.rs\"]\nmod rollbacks;\n\nfn main() {\n    rollbacks::generate();\n    println!(\"cargo::rerun-if-changed=database/migrations\");\n}\n"
        );
        assert_eq!(wire_build(Some(&wired)).unwrap(), wired);
        assert!(wire_build(None).unwrap().contains("rollbacks::generate();"));
        assert_eq!(wire_build(Some("fn main() -> () {}\n")), None);
    }

    #[test]
    fn wraps_the_migrations_macro_once() {
        let app = format!("use laravel::Application;\n\n{MACRO}\n\npub fn configure() {{}}\n");
        let wrapped = wrap_macro(&app).unwrap();
        assert!(wrapped.contains("#[allow(dead_code)]\nmod migration_files {"));
        assert!(wrapped.contains("use migration_files::migrations;"));
        assert_eq!(wrap_macro(&wrapped), None);
    }

    #[test]
    fn adds_rollback_to_stock_migrations_only() {
        let users = with_rollback(STOCK_USERS).unwrap();
        assert!(users.ends_with(
            "\npub async fn rollback(tx: &mut Transaction<'_>) -> laravel::Result<()> {\n    tx.schema().drop_if_exists(\"users\").await\n}\n"
        ));
        assert_eq!(with_rollback(&users), None);

        let cache = with_rollback("laravel::cache::tables!();\n").unwrap();
        assert_eq!(
            cache,
            "laravel::cache::tables!();\n\npub async fn rollback(tx: &mut laravel::db::Transaction<'_>) -> laravel::Result<()> {\n    tx.schema().drop_if_exists(\"cache_locks\").await?;\n    tx.schema().drop_if_exists(\"cache\").await\n}\n"
        );
        assert_eq!(with_rollback(&cache), None);

        let edited = STOCK_USERS.replace("table.string(\"name\");", "table.string(\"nickname\");");
        assert_eq!(with_rollback(&edited), None);
    }
}
