//! Installs the `make:*` commands in the application, at `app/Console/Commands/`, so
//! `laravel make:model Post` works like `php artisan make:model Post`.

use std::fs;
use std::path::Path;

use crate::generated::{self, Action};
use crate::plan::Plan;

const CONSOLE: &str = "app/Console/mod.rs";
const DIR: &str = "app/Console/Commands";

/// The files this package installs, with their contents.
pub const FILES: &[(&str, &str)] = &[
    ("Generator.rs", include_str!("../templates/Generator.rs")),
    ("Make.rs", include_str!("../templates/Make.rs")),
];

/// Adds the writes that install or update the commands. Files you edited and whose marker line you
/// removed are left alone.
pub fn add(root: &Path, plan: &mut Plan) {
    let Some(console) = current(root, plan, CONSOLE) else {
        if !plan.moves.is_empty() || root.join("bootstrap/lib.rs").is_file() {
            plan.warnings.push(format!(
                "{CONSOLE} not found; the make:model, make:controller, make:request and make:middleware commands were not installed"
            ));
        }
        return;
    };

    for (name, contents) in FILES {
        let rel = format!("{DIR}/{name}");
        match generated::action(&rel, current(root, plan, &rel).as_deref(), contents) {
            Action::Write => set(plan, &rel, &generated::stamp(contents)),
            Action::Keep => {}
            Action::KeepEdited(diff) => plan.kept.push((rel, diff)),
        }
    }

    let mod_rs = format!("{DIR}/mod.rs");
    let commands = current(root, plan, &mod_rs).unwrap_or_default();
    let mut updated = commands.clone();
    for (name, _) in FILES {
        let ident = name.trim_end_matches(".rs").to_ascii_lowercase();
        if !declares(&updated, &ident) {
            updated = format!("{updated}#[path = \"{name}\"]\nmod {ident};\n");
        }
    }
    if updated != commands {
        set(plan, &mod_rs, &updated);
    }

    if !declares(&console, "commands") {
        let console = format!("#[path = \"Commands/mod.rs\"]\nmod commands;\n{console}");
        set(plan, CONSOLE, &console);
    }
}

pub(crate) fn declares(source: &str, ident: &str) -> bool {
    source.lines().any(|line| {
        let line = line.trim();
        line == format!("mod {ident};") || line == format!("pub mod {ident};")
    })
}

/// A file's contents as the plan leaves them: written by the plan, moved there, or as it is on disk.
pub(crate) fn current(root: &Path, plan: &Plan, rel: &str) -> Option<String> {
    match plan.writes.get(rel) {
        Some(bytes) => String::from_utf8(bytes.clone()).ok(),
        None if plan.moves.iter().any(|(from, _)| from == rel) => None,
        None => match plan.moves.iter().find(|(_, to)| to == rel) {
            Some((from, _)) => fs::read_to_string(root.join(from)).ok(),
            None => fs::read_to_string(root.join(rel)).ok(),
        },
    }
}

pub(crate) fn set(plan: &mut Plan, rel: &str, contents: &str) {
    let is_new = !plan.writes.contains_key(rel);
    plan.writes.insert(rel.to_owned(), contents.as_bytes().to_vec());
    if is_new && !plan.edited.iter().any(|file| file == rel) && !plan.moves.iter().any(|(_, to)| to == rel) {
        plan.edited.push(rel.to_owned());
    }
}
