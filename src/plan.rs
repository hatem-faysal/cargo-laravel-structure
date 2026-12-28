//! Works out every change in memory before anything on disk is touched.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::cargo_toml::{self, Layout};
use crate::edits::{self, Edit, LineIndex};
use crate::modules::{self, ModDecl};
use crate::paths::{self, file_name, parent, relative};
use crate::rename::rename_edits;
use crate::rules::{MODULE_RENAMES, SKIP_DIRS};

const OLD_ROOTS: &[&str] = &["src/lib.rs", "src/main.rs"];
const NEW_ROOTS: &[&str] = &[cargo_toml::LIB_PATH, cargo_toml::MAIN_PATH];

#[derive(Debug, Default)]
pub struct Plan {
    /// Files below `src/` and where they go.
    pub moves: Vec<(String, String)>,
    /// Final contents of every file that is written, new or changed.
    pub writes: BTreeMap<String, Vec<u8>>,
    /// Files that stay where they are but change.
    pub edited: Vec<String>,
    /// Markdown files whose paths were updated.
    pub docs: Vec<String>,
    pub warnings: Vec<String>,
    /// The database the project now uses, when `.env` sets one up.
    pub database: Option<String>,
    /// Installed files you edited, kept as they are, with the diff the update would apply.
    pub kept: Vec<(String, String)>,
}

pub enum Outcome {
    Plan(Plan),
    AlreadyStructured,
}

pub fn build(root: &Path) -> Result<Outcome> {
    let manifest_path = root.join("Cargo.toml");
    let manifest = fs::read_to_string(&manifest_path).with_context(|| {
        format!(
            "no Cargo.toml in {}; run this inside your Laravel for Rust project",
            root.display()
        )
    })?;

    if !cargo_toml::depends_on_laravel(&manifest)? {
        bail!(
            "{} doesn't depend on `laravel-rust`; run this inside a Laravel for Rust project (laravel new example-app --rust)",
            manifest_path.display()
        );
    }
    if let Layout::Structured = cargo_toml::layout(&manifest)? {
        return Ok(Outcome::AlreadyStructured);
    }
    if !root.join("src/lib.rs").is_file() {
        if root.join(cargo_toml::LIB_PATH).is_file() {
            return Ok(Outcome::AlreadyStructured);
        }
        bail!("no src/lib.rs found; is this a Laravel for Rust project?");
    }
    if root.join("src/bin").is_dir() {
        bail!("src/bin/ is not supported yet; move those binaries out of src/ first");
    }

    let mut plan = Plan::default();

    // 1. Where every file below src/ goes.
    let src_files = list_files(root, "src")?;
    let src_dirs: BTreeSet<String> = src_files.iter().flat_map(|file| ancestors(parent(file))).collect();
    let mut new_path: HashMap<String, String> = HashMap::new();
    let mut taken: HashMap<String, String> = HashMap::new();
    for file in &src_files {
        let rel = file.strip_prefix("src/").unwrap_or(file);
        let to = paths::map_src_file(rel, |dir| src_dirs.contains(&format!("src/{dir}")));
        if let Some(other) = taken.insert(to.clone(), file.clone()) {
            bail!("{other} and {file} would both move to {to}; rename one of them first");
        }
        if root.join(&to).exists() {
            bail!("{to} already exists; move it away first so {file} can take its place");
        }
        new_path.insert(file.clone(), to.clone());
        plan.moves.push((file.clone(), to));
    }
    let moved = |path: &str| new_path.get(path).cloned().unwrap_or_else(|| path.to_owned());
    let exists = |path: &str| root.join(path).is_file();

    // 2. The module tree, following every `mod` from the crate roots.
    let mut sources: HashMap<String, String> = HashMap::new();
    let mut modules: HashMap<String, Vec<String>> = HashMap::new();
    let mut decls: HashMap<String, Vec<(ModDecl, String)>> = HashMap::new();
    let mut queue: VecDeque<(String, Vec<String>)> = OLD_ROOTS
        .iter()
        .filter(|root_file| exists(root_file))
        .map(|root_file| ((*root_file).to_owned(), Vec::new()))
        .collect();
    while let Some((file, module)) = queue.pop_front() {
        if modules.contains_key(&file) {
            continue;
        }
        let source = read(root, &file)?;
        let mut found = Vec::new();
        for decl in modules::parse_decls(&file, &source)? {
            match modules::resolve(&file, &decl, OLD_ROOTS, exists) {
                Some(target) if exists(&target) => {
                    let mut child = module.clone();
                    child.push(decl.ident.clone());
                    queue.push_back((target.clone(), child));
                    found.push((decl, target));
                }
                _ => plan.warnings.push(format!(
                    "{file}: no file found for `mod {};`, left unchanged",
                    decl.ident
                )),
            }
        }
        decls.insert(file.clone(), found);
        modules.insert(file.clone(), module);
        sources.insert(file, source);
    }
    for file in src_files
        .iter()
        .filter(|f| f.ends_with(".rs") && !modules.contains_key(*f))
    {
        plan.warnings.push(format!(
            "{file} is not loaded by any `mod`, so Rust ignores it; moved anyway"
        ));
    }

    // 3. Edit every Rust file: `#[path]` for moved modules and renamed module paths.
    for file in list_files(root, "")?.into_iter().filter(|f| f.ends_with(".rs")) {
        let source = match sources.get(&file) {
            Some(source) => source.clone(),
            None => read(root, &file)?,
        };
        let module = modules.get(&file);
        let mut changes: Vec<Edit> = rename_edits(&source, module.map(Vec::as_slice), MODULE_RENAMES)
            .with_context(|| format!("could not read the tokens of {file}"))?;
        changes.extend(
            crate::includes::include_edits(&source, &file, &moved(&file), &moved)
                .with_context(|| format!("could not read the tokens of {file}"))?,
        );
        if let Some(file_decls) = decls.get(&file) {
            let module = module.cloned().unwrap_or_default();
            changes.extend(path_edits(&source, &moved(&file), &module, file_decls, &moved));
        }
        let updated = edits::apply(&source, changes);

        let to = moved(&file);
        if to != file {
            plan.writes.insert(to, updated.into_bytes());
        } else if updated != source {
            plan.writes.insert(file.clone(), updated.into_bytes());
            plan.edited.push(file);
        }
    }

    // 4. Other files below src/ move as they are.
    for (from, to) in &plan.moves {
        if !plan.writes.contains_key(to) {
            let bytes = fs::read(root.join(from)).with_context(|| format!("could not read {from}"))?;
            plan.writes.insert(to.clone(), bytes);
        }
    }

    // 5. Cargo.toml.
    let has_main = exists("src/main.rs");
    plan.writes.insert(
        "Cargo.toml".into(),
        cargo_toml::update(&manifest, has_main)?.into_bytes(),
    );
    plan.edited.push("Cargo.toml".into());

    // 6. package.json: `laravel dev` restarts the server when watched folders change.
    if exists("package.json") {
        let mut folders: Vec<String> = plan
            .moves
            .iter()
            .filter_map(|(_, to)| to.split('/').next().map(str::to_owned))
            .collect();
        folders.sort();
        folders.dedup();
        let text = read(root, "package.json")?;
        let updated = crate::package_json::update(&text, &folders);
        if updated != text {
            plan.writes.insert("package.json".into(), updated.into_bytes());
            plan.edited.push("package.json".into());
        }
    }

    // 7. Markdown docs.
    for file in list_files(root, "")?.into_iter().filter(|f| f.ends_with(".md")) {
        if fs::symlink_metadata(root.join(&file)).is_ok_and(|m| m.file_type().is_symlink()) {
            continue;
        }
        let text = read(root, &file)?;
        let updated = crate::docs::update(&text);
        if updated != text {
            plan.writes.insert(file.clone(), updated.into_bytes());
            plan.docs.push(file);
        }
    }

    Ok(Outcome::Plan(plan))
}

/// `#[path]` edits for the `mod` declarations of one file, now living at `file_new`.
fn path_edits(
    source: &str,
    file_new: &str,
    module: &[String],
    decls: &[(ModDecl, String)],
    moved: &impl Fn(&str) -> String,
) -> Vec<Edit> {
    let index = LineIndex::new(source);
    let mut out = Vec::new();
    for (decl, target_old) in decls {
        let target_new = moved(target_old);
        let ident = renamed_ident(module, &decl.ident);
        let wanted = relative(parent(file_new), &target_new);

        match &decl.path_attr {
            Some((current, start, end)) => {
                if *current != wanted {
                    out.push(Edit {
                        start: index.offset(*start),
                        end: index.offset(*end),
                        text: format!("\"{wanted}\""),
                    });
                }
            }
            None => {
                let defaults = modules::default_targets(file_new, &ident, NEW_ROOTS);
                if !defaults.contains(&target_new) {
                    let item_start = index.offset(decl.start);
                    let line_start = index.line_start(decl.start);
                    let indent = &source[line_start..item_start];
                    let text = if indent.chars().all(char::is_whitespace) {
                        format!("#[path = \"{wanted}\"]\n{indent}")
                    } else {
                        format!("#[path = \"{wanted}\"] ")
                    };
                    out.push(Edit {
                        start: item_start,
                        end: item_start,
                        text,
                    });
                }
            }
        }
    }
    out
}

fn renamed_ident(module: &[String], ident: &str) -> String {
    MODULE_RENAMES
        .iter()
        .find(|rename| rename.from == ident && rename.parent.iter().copied().eq(module.iter().map(String::as_str)))
        .map_or_else(|| ident.to_owned(), |rename| rename.to.to_owned())
}

fn read(root: &Path, file: &str) -> Result<String> {
    fs::read_to_string(root.join(file)).with_context(|| format!("could not read {file}"))
}

fn ancestors(dir: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = dir;
    while !current.is_empty() {
        out.push(current.to_owned());
        current = parent(current);
    }
    out
}

/// Files below `dir` (relative to `root`), skipping build output and dependencies.
pub fn list_files(root: &Path, dir: &str) -> Result<Vec<String>> {
    let mut out = Vec::new();
    let mut stack: Vec<PathBuf> = vec![root.join(dir)];
    while let Some(current) = stack.pop() {
        let Ok(entries) = fs::read_dir(&current) else { continue };
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                if !SKIP_DIRS.contains(&file_name(&rel)) {
                    stack.push(path);
                }
            } else {
                out.push(rel);
            }
        }
    }
    out.sort();
    Ok(out)
}
