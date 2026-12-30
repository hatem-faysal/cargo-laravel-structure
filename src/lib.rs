//! Reorganizes a Laravel for Rust application into the Laravel PHP folder structure.
//!
//! The rules live in [`rules`]; everything else applies them.

pub mod cargo_toml;
pub mod commands;
pub mod database;
pub mod docs;
pub mod edits;
pub mod generated;
pub mod includes;
pub mod make;
pub mod modules;
pub mod package_json;
pub mod paths;
pub mod plan;
pub mod rename;
pub mod rollback;
pub mod rules;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

pub use plan::{Outcome, Plan};

#[derive(Debug, Clone)]
pub struct Options {
    pub root: PathBuf,
    /// Show the changes without making them.
    pub dry_run: bool,
    /// Skip `cargo check` after the move.
    pub check: bool,
}

pub enum Report {
    /// Nothing to change. Lists the installed files you edited, which were kept.
    AlreadyStructured(Vec<(String, String)>),
    DryRun(Plan),
    Done(Plan),
}

/// The diff of every file the plan changes, against how it is now. A moved file is compared
/// with its old place, so a move without edits shows no diff.
pub fn diffs(root: &Path, plan: &Plan) -> Vec<(String, String)> {
    plan.writes
        .iter()
        .filter_map(|(rel, bytes)| {
            let from = plan
                .moves
                .iter()
                .find(|(_, to)| to == rel)
                .map_or(rel.as_str(), |(from, _)| from.as_str());
            let old = fs::read_to_string(root.join(from)).unwrap_or_default();
            let new = String::from_utf8_lossy(bytes);
            let label = if from == rel {
                rel.clone()
            } else {
                format!("{from} → {rel}")
            };
            let diff = make::generator::unified_diff(&label, &old, &new);
            (!diff.is_empty()).then(|| (rel.clone(), diff))
        })
        .collect()
}

pub fn run(options: &Options) -> Result<Report> {
    let root = &options.root;
    let mut plan = match plan::build(root)? {
        Outcome::AlreadyStructured => Plan::default(),
        Outcome::Plan(plan) => plan,
    };
    add_database(root, &mut plan)?;
    commands::add(root, &mut plan);
    rollback::add(root, &mut plan);
    if plan.writes.is_empty() && plan.moves.is_empty() {
        return Ok(Report::AlreadyStructured(plan.kept));
    }
    if options.dry_run {
        return Ok(Report::DryRun(plan));
    }

    let mut transaction = Transaction::new(root);
    if let Err(error) = apply(&plan, &mut transaction) {
        transaction.rollback();
        return Err(error.context("the move failed; your project was restored"));
    }
    if options.check {
        if let Err(error) = cargo_check(root) {
            transaction.rollback();
            return Err(error.context("your project was restored to how it was"));
        }
    }
    transaction.cleanup_empty_dirs(&plan);
    Ok(Report::Done(plan))
}

fn apply(plan: &Plan, transaction: &mut Transaction) -> Result<()> {
    for (path, bytes) in &plan.writes {
        transaction.write(path, bytes)?;
    }
    for (from, _) in &plan.moves {
        transaction.remove(from)?;
    }
    Ok(())
}

/// Adds the `.env` and `Cargo.toml` changes that set up the database from `DB_*` in `.env`.
fn add_database(root: &Path, plan: &mut Plan) -> Result<()> {
    let Ok(env) = fs::read_to_string(root.join(".env")) else {
        return Ok(());
    };
    let manifest = match plan.writes.get("Cargo.toml") {
        Some(bytes) => String::from_utf8(bytes.clone()).context("Cargo.toml is not UTF-8")?,
        None => fs::read_to_string(root.join("Cargo.toml")).context("could not read Cargo.toml")?,
    };
    let config = match plan.writes.get("config/database.rs") {
        Some(bytes) => String::from_utf8(bytes.clone()).ok(),
        None if plan.moves.iter().any(|(from, _)| from == "src/config/database.rs") => None,
        None => fs::read_to_string(root.join("config/database.rs")).ok(),
    };
    let changes = database::plan(&env, &manifest, config.as_deref())?;
    if let Some(diff) = changes.config_kept {
        plan.kept.push(("config/database.rs".into(), diff));
    }
    if let Some(config) = changes.config {
        let moved = plan.writes.contains_key("config/database.rs");
        plan.writes.insert("config/database.rs".into(), config.into_bytes());
        if !moved {
            plan.edited.push("config/database.rs".into());
        }
    }
    if let Some(env) = changes.env {
        plan.writes.insert(".env".into(), env.into_bytes());
        plan.edited.push(".env".into());
    }
    if let Some(manifest) = changes.manifest {
        plan.writes.insert("Cargo.toml".into(), manifest.into_bytes());
        if !plan.edited.iter().any(|file| file == "Cargo.toml") {
            plan.edited.push("Cargo.toml".into());
        }
    }
    if plan.writes.contains_key(".env")
        || plan.writes.contains_key("config/database.rs")
        || plan.edited.iter().any(|f| f == "Cargo.toml")
    {
        plan.database = changes.summary;
    }
    Ok(())
}

fn cargo_check(root: &Path) -> Result<()> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    eprintln!("Running cargo check...");
    let status = Command::new(cargo)
        .args(["check", "--all-targets", "--quiet"])
        .current_dir(root)
        .status()
        .context("could not run cargo")?;
    if !status.success() {
        bail!("cargo check failed after the move (see the errors above)");
    }
    Ok(())
}

/// Remembers how every touched file looked, so a failed move can be undone.
struct Transaction {
    root: PathBuf,
    originals: Vec<(PathBuf, Option<Vec<u8>>)>,
    created_dirs: Vec<PathBuf>,
}

impl Transaction {
    fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            originals: Vec::new(),
            created_dirs: Vec::new(),
        }
    }

    fn remember(&mut self, path: &Path) -> Result<()> {
        let original = if path.exists() { Some(fs::read(path)?) } else { None };
        self.originals.push((path.to_path_buf(), original));
        Ok(())
    }

    fn write(&mut self, rel: &str, bytes: &[u8]) -> Result<()> {
        let path = self.root.join(rel);
        self.remember(&path)?;
        if let Some(dir) = path.parent() {
            let mut missing = Vec::new();
            let mut current = dir;
            while !current.exists() {
                missing.push(current.to_path_buf());
                match current.parent() {
                    Some(up) => current = up,
                    None => break,
                }
            }
            fs::create_dir_all(dir).with_context(|| format!("could not create {}", dir.display()))?;
            self.created_dirs.extend(missing.into_iter().rev());
        }
        fs::write(&path, bytes).with_context(|| format!("could not write {rel}"))
    }

    fn remove(&mut self, rel: &str) -> Result<()> {
        let path = self.root.join(rel);
        self.remember(&path)?;
        fs::remove_file(&path).with_context(|| format!("could not remove {rel}"))
    }

    fn rollback(&mut self) {
        for (path, original) in self.originals.drain(..).rev() {
            let _ = match original {
                Some(bytes) => path
                    .parent()
                    .map_or(Ok(()), fs::create_dir_all)
                    .and_then(|()| fs::write(&path, bytes)),
                None => fs::remove_file(&path),
            };
        }
        for dir in self.created_dirs.drain(..).rev() {
            let _ = fs::remove_dir(dir);
        }
    }

    /// Removes the folders below `src/` that the move emptied, and `src/` itself.
    fn cleanup_empty_dirs(&self, plan: &Plan) {
        let mut dirs: Vec<PathBuf> = plan
            .moves
            .iter()
            .flat_map(|(from, _)| {
                Path::new(from)
                    .ancestors()
                    .skip(1)
                    .map(Path::to_path_buf)
                    .collect::<Vec<_>>()
            })
            .filter(|dir| dir.starts_with("src"))
            .collect();
        dirs.sort();
        dirs.dedup();
        for dir in dirs.iter().rev() {
            let _ = fs::remove_dir(self.root.join(dir));
        }
    }
}
