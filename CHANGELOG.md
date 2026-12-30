# Changelog

## 0.7.0

- `laravel migrate:rollback`, as in Laravel PHP, with `--step`, `--batch`, `--database` and `--force`. A migration is rolled back by its `rollback` function, Laravel PHP's `down`, since Laravel for Rust refuses a function named `down`. If a migration to roll back has no `rollback`, nothing is rolled back.
- `laravel make:migration` writes `rollback` next to `migrate`, as `php artisan make:migration` writes `down` next to `up`. It guesses the table and takes `--create` and `--table` as Laravel for Rust's own command does.
- The migrations `laravel new` writes get their `rollback` while they are unchanged.

## 0.6.1

- README: add a Links section.

## 0.6.0

- Safe to run twice, also on an existing project:
  - `laravel make:*` on a file that already exists changes nothing, not even `mod.rs`, and prints the difference from a new one.
  - `--dry-run` prints the diff of every change.
  - Installed files (`config/database.rs`, `app/Console/Commands/*`) carry a checksum. A file you edited is kept on the next run, and the tool prints what the update would change.

## 0.5.2

- README: the Docker example is now step by step, from `laravel new` to `docker compose down`.

## 0.5.1

- README: a step-by-step Docker example, for development with restart on save and for production.

## 0.5.0

- `.env` holds only Laravel PHP's `DB_CONNECTION`, `DB_HOST`, `DB_PORT`, `DB_DATABASE`, `DB_USERNAME` and `DB_PASSWORD`. The tool installs a `config/database.rs` that reads them, and removes the `DATABASE_URL` line it used to write. A `config/database.rs` you changed by hand is left alone, and then the tool writes `DATABASE_URL` as before.
- Refuses to run on a project that doesn't depend on `laravel-rust`.

## 0.4.2

- README: a step-by-step Getting started: the first time, every time after that, and what to run after a change, with the exact `.env` lines to replace.

## 0.4.1

- README: the full CRUD example is now on the main page instead of `docs/CRUD.md`.

## 0.4.0

- `laravel make:model`, `make:controller`, `make:request` and `make:middleware`: the tool installs them in the application, in `app/Console/Commands/`, next to Laravel's own commands. Each command makes one file.
- Removed the `artisan` command from 0.3.0; use `laravel` for everything.
- A complete, tested CRUD reference.

## 0.3.0

- New `artisan` command, installed with the package. `make:model` (with `-m` and `-c`), `make:controller` (with `--model`), `make:request` and `make:middleware` create the file in its Laravel folder and register it in `mod.rs`. `test` runs `cargo test`; every other command runs through `laravel`.
- README: the command table and the posts example use `artisan`.

## 0.2.0

- Sets up the database from Laravel PHP's `DB_*` values in `.env`: writes `DATABASE_URL` and turns on the matching driver (`database-mysql`, `database-postgres` or `database-sqlite`) in `Cargo.toml`. Run it again after changing the database.
- No longer requires a git commit before running. `--force` is removed; use `--dry-run` to preview.
- README: Laravel PHP to Laravel for Rust command table, and a migration, model, controller and route example.

## 0.1.1

- `--help` now shows the command as `cargo laravel-structure`.

## 0.1.0

- First release.
- Moves a Laravel for Rust application into the Laravel folder structure: `app/`, `bootstrap/`, `config/` and `routes/`.
- Renames the `http::handlers` module to `http::controllers` and uses PascalCase file names.
- Updates `Cargo.toml`, `package.json`, `include_str!` paths and Markdown docs.
- Refuses to run with uncommitted changes, rolls everything back if the build fails, and supports `--dry-run`.
