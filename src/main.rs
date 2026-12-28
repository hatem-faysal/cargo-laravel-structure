use std::path::PathBuf;
use std::process::ExitCode;

use cargo_laravel_structure::{Options, Plan, Report, diffs, run};
use clap::Parser;

/// Move a Laravel for Rust application into the Laravel PHP folder structure.
///
/// src/http/handlers → app/Http/Controllers, src/models → app/Models,
/// src/routes → routes, src/config → config, src/lib.rs → bootstrap/lib.rs, ...
/// Also sets up the database from the DB_* values in .env, and adds laravel make:model and friends.
#[derive(Parser)]
#[command(
    name = "cargo laravel-structure",
    bin_name = "cargo laravel-structure",
    version,
    about
)]
struct Args {
    /// The project folder.
    #[arg(long, default_value = ".")]
    path: PathBuf,

    /// Show what would change without changing anything.
    #[arg(long)]
    dry_run: bool,

    /// Skip `cargo check` after the move.
    #[arg(long)]
    no_check: bool,
}

fn main() -> ExitCode {
    // `cargo laravel-structure` runs `cargo-laravel-structure laravel-structure ...`.
    let args = std::env::args_os()
        .enumerate()
        .filter(|(i, arg)| !(*i == 1 && arg == "laravel-structure"))
        .map(|(_, arg)| arg);
    let args = Args::parse_from(args);

    let options = Options {
        root: args.path,
        dry_run: args.dry_run,
        check: !args.no_check,
    };

    match run(&options) {
        Ok(Report::AlreadyStructured(kept)) => {
            print_kept(&kept);
            println!(
                "This project already uses the Laravel structure and its database settings are up to date. Nothing to do."
            );
            ExitCode::SUCCESS
        }
        Ok(Report::DryRun(plan)) => {
            print_plan(&plan);
            let changes = diffs(&options.root, &plan);
            if !changes.is_empty() {
                println!("\nChanges:\n");
                for (_, diff) in &changes {
                    println!("{diff}");
                }
            }
            println!("\nDry run: nothing was changed. Run without --dry-run to apply.");
            ExitCode::SUCCESS
        }
        Ok(Report::Done(plan)) => {
            print_plan(&plan);
            println!("\nDone.");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

/// Installed files you edited: kept as they are, with what the update would change.
fn print_kept(kept: &[(String, String)]) {
    for (file, diff) in kept {
        println!("Kept {file}: you edited it, so it was not updated. The update would change:\n{diff}");
    }
    if !kept.is_empty() {
        println!("To take the update, delete the file and run cargo laravel-structure again.\n");
    }
}

fn print_plan(plan: &Plan) {
    print_kept(&plan.kept);
    if !plan.moves.is_empty() {
        println!("Move ({} files):", plan.moves.len());
        let width = plan.moves.iter().map(|(from, _)| from.len()).max().unwrap_or(0);
        for (from, to) in &plan.moves {
            println!("  {from:<width$}  →  {to}");
        }
        println!();
    }
    if let Some(database) = &plan.database {
        println!("Database: {database}\n");
    }
    if !plan.edited.is_empty() {
        println!("Update:");
        for file in &plan.edited {
            println!("  {file}");
        }
    }
    if !plan.docs.is_empty() {
        println!("\nUpdate paths in docs:");
        for file in &plan.docs {
            println!("  {file}");
        }
    }
    if !plan.warnings.is_empty() {
        println!("\nWarnings:");
        for warning in &plan.warnings {
            println!("  {warning}");
        }
    }
}
