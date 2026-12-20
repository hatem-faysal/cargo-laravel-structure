//! Every rule the tool follows lives in this file.
//!
//! To support a new folder or rename another module, add one line here.

/// How the files below a rule are named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    /// Laravel's class style: `user_controller.rs` becomes `UserController.rs`,
    /// `api/` becomes `Api/`. `mod.rs` keeps its name.
    Pascal,
    /// Names stay as they are, like `routes/web.rs` and `config/database.rs`.
    Keep,
}

/// Moves a folder below `src/` to its Laravel location.
pub struct DirRule {
    /// The folder, relative to `src/`. The empty string matches anything.
    pub from: &'static str,
    /// The new folder, relative to the project root.
    pub to: &'static str,
    pub case: Case,
}

/// The longest matching `from` wins, so the empty fallback must stay last.
#[rustfmt::skip]
pub const DIR_RULES: &[DirRule] = &[
    DirRule { from: "http/handlers", to: "app/Http/Controllers", case: Case::Pascal },
    DirRule { from: "http",          to: "app/Http",             case: Case::Pascal },
    DirRule { from: "config",        to: "config",               case: Case::Keep },
    DirRule { from: "routes",        to: "routes",               case: Case::Keep },
    // Everything else (models, console, events, services, jobs, ...) goes under app/.
    DirRule { from: "",              to: "app",                  case: Case::Pascal },
];

/// Files directly in `src/` that move to `bootstrap/`, keeping their names.
pub const BOOTSTRAP_DIR: &str = "bootstrap";
pub const BOOTSTRAP_FILES: &[&str] = &["lib.rs", "main.rs", "app.rs", "testing.rs"];

/// Renames a module so code reads like Laravel, e.g. `crate::http::controllers`.
pub struct ModuleRename {
    /// The module that contains the renamed module, from the crate root.
    pub parent: &'static [&'static str],
    pub from: &'static str,
    pub to: &'static str,
}

#[rustfmt::skip]
pub const MODULE_RENAMES: &[ModuleRename] = &[
    ModuleRename { parent: &["http"], from: "handlers", to: "controllers" },
];

/// Folders the tool never reads or changes.
pub const SKIP_DIRS: &[&str] = &["target", "node_modules", "vendor", ".git"];
