# Changelog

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
