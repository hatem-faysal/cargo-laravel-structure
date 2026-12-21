//! `artisan`: Laravel PHP's `php artisan` for a Laravel for Rust application.
//!
//! `make:model`, `make:controller`, `make:request` and `make:middleware` create the file in its
//! Laravel place and register it. `test` runs `cargo test`. Every other command goes to the
//! `laravel` command: `artisan migrate`, `artisan serve`, `artisan migrate:fresh --seed`, ...

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use anyhow::{Context, Result, bail};
use cargo_laravel_structure::make::{self, Made};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "artisan",
    version,
    about = "Laravel's artisan for Laravel for Rust.",
    after_help = "Every other command runs through `laravel`, e.g. `artisan migrate`, `artisan serve`, \
                  `artisan migrate:fresh --seed`, `artisan make:migration create_posts_table`, `artisan list`."
)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a model in app/Models.
    #[command(name = "make:model")]
    Model {
        /// The model name, e.g. Post.
        name: String,
        /// Also create a migration for the model's table.
        #[arg(short, long)]
        migration: bool,
        /// Also create a controller for the model.
        #[arg(short, long)]
        controller: bool,
    },
    /// Create a controller in app/Http/Controllers.
    #[command(name = "make:controller")]
    Controller {
        /// The controller name, e.g. PostController or Api/PostController.
        name: String,
        /// Generate index and show for this model.
        #[arg(long)]
        model: Option<String>,
    },
    /// Create a form request in app/Http/Requests.
    #[command(name = "make:request")]
    Request {
        /// The request name, e.g. StorePostRequest.
        name: String,
    },
    /// Create a middleware in app/Http/Middleware.
    #[command(name = "make:middleware")]
    Middleware {
        /// The middleware name, e.g. EnsureTokenIsValid.
        name: String,
    },
    /// Run the tests (cargo test).
    Test {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<OsString>,
    },
    #[command(external_subcommand)]
    Laravel(Vec<OsString>),
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<ExitCode> {
    let args = Args::parse();
    let root = project_root()?;
    match args.command {
        Commands::Model {
            name,
            migration,
            controller,
        } => {
            let made = make::model(&root, &name)?;
            report("Model", &made);
            let class = made_class(&made);
            if controller {
                let made = make::controller(&root, &format!("{class}Controller"), Some(&class))?;
                report("Controller", &made);
            }
            if migration {
                return laravel(&root, ["make:migration".into(), make::migration_name(&class).into()]);
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::Controller { name, model } => {
            report("Controller", &make::controller(&root, &name, model.as_deref())?);
            Ok(ExitCode::SUCCESS)
        }
        Commands::Request { name } => {
            report("Request", &make::request(&root, &name)?);
            Ok(ExitCode::SUCCESS)
        }
        Commands::Middleware { name } => {
            report("Middleware", &make::middleware(&root, &name)?);
            Ok(ExitCode::SUCCESS)
        }
        Commands::Test { args } => status(Command::new(cargo()).arg("test").args(args).current_dir(&root)),
        Commands::Laravel(args) => laravel(&root, args),
    }
}

/// The new file's name without folders and `.rs`: `app/Models/Post.rs` → `Post`.
fn made_class(made: &Made) -> String {
    made.created
        .iter()
        .rev()
        .find(|file| !file.ends_with("mod.rs"))
        .and_then(|file| Path::new(file).file_stem())
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn report(kind: &str, made: &Made) {
    for file in made.created.iter().filter(|f| !f.ends_with("mod.rs")) {
        println!("{kind} [{file}] created successfully.");
    }
    for file in made
        .created
        .iter()
        .filter(|f| f.ends_with("mod.rs"))
        .chain(&made.updated)
    {
        println!("  registered in {file}");
    }
}

/// The nearest folder, from here up, with a `Cargo.toml`.
fn project_root() -> Result<PathBuf> {
    let here = std::env::current_dir()?;
    here.ancestors()
        .find(|dir| dir.join("Cargo.toml").is_file())
        .map(Path::to_path_buf)
        .context("run artisan inside your Laravel for Rust project")
}

fn laravel<I: IntoIterator<Item = OsString>>(root: &Path, args: I) -> Result<ExitCode> {
    let mut command = Command::new(laravel_program()?);
    command.args(args).current_dir(root);
    status(&mut command)
}

/// `laravel` from PATH, or where the Laravel installer puts it.
fn laravel_program() -> Result<PathBuf> {
    let installed = std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".laravel/bin/laravel"));
    let on_path = std::env::var_os("PATH")
        .into_iter()
        .flat_map(|paths| std::env::split_paths(&paths).collect::<Vec<_>>())
        .map(|dir| dir.join("laravel"))
        .find(|path| path.is_file());
    match on_path.or(installed.filter(|path| path.is_file())) {
        Some(path) => Ok(path),
        None => bail!("the `laravel` command was not found; install it from https://laravel.com/docs/installation"),
    }
}

fn cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
}

fn status(command: &mut Command) -> Result<ExitCode> {
    let status = command.status().context("could not run the command")?;
    Ok(match status.code() {
        Some(0) => ExitCode::SUCCESS,
        Some(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        None => ExitCode::FAILURE,
    })
}
