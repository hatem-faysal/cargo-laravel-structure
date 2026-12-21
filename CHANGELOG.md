# Changelog

## 0.1.1

- `--help` now shows the command as `cargo laravel-structure`.

## 0.1.0

- First release.
- Moves a Laravel for Rust application into the Laravel folder structure: `app/`, `bootstrap/`, `config/` and `routes/`.
- Renames the `http::handlers` module to `http::controllers` and uses PascalCase file names.
- Updates `Cargo.toml`, `package.json`, `include_str!` paths and Markdown docs.
- Refuses to run with uncommitted changes, rolls everything back if the build fails, and supports `--dry-run`.
