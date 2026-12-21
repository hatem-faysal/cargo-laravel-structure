use std::path::PathBuf;
use std::process::ExitCode;

use cargo_laravel_structure::{Options, Plan, Report, run};
use clap::Parser;

/// Move a Laravel for Rust application into the Laravel PHP folder structure.
///
/// src/http/handlers → app/Http/Controllers, src/models → app/Models,
/// src/routes → routes, src/config → config, src/lib.rs → bootstrap/lib.rs, ...
#[derive(Parser)]
#[command(name = "cargo laravel-structure", bin_name = "cargo laravel-structure", version, about)]
struct Args {
    /// The project folder.
    #[arg(long, default_value = ".")]
    path: PathBuf,

    /// Show what would change without changing anything.
    #[arg(long)]
    dry_run: bool,

    /// Run even if the project has uncommitted changes or is not in git.
    #[arg(long)]
    force: bool,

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
        force: args.force,
        check: !args.no_check,
    };

    match run(&options) {
        Ok(Report::AlreadyStructured) => {
            println!("This project already uses the Laravel structure. Nothing to do.");
            ExitCode::SUCCESS
        }
        Ok(Report::DryRun(plan)) => {
            print_plan(&plan);
            println!("\nDry run: nothing was changed. Run without --dry-run to apply.");
            ExitCode::SUCCESS
        }
        Ok(Report::Done(plan)) => {
            print_plan(&plan);
            println!("\nDone. Your project now uses the Laravel structure.");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn print_plan(plan: &Plan) {
    println!("Move ({} files):", plan.moves.len());
    let width = plan.moves.iter().map(|(from, _)| from.len()).max().unwrap_or(0);
    for (from, to) in &plan.moves {
        println!("  {from:<width$}  →  {to}");
    }
    if !plan.edited.is_empty() {
        println!("\nUpdate:");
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
