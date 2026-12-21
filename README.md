# cargo-laravel-structure

[![CI](https://github.com/hatem-faysal/cargo-laravel-structure/actions/workflows/ci.yml/badge.svg)](https://github.com/hatem-faysal/cargo-laravel-structure/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/cargo-laravel-structure.svg)](https://crates.io/crates/cargo-laravel-structure)

Give your [Laravel for Rust](https://laravel.com/rust) application the folder structure every Laravel developer already knows.

```text
src/http/handlers/   →  app/Http/Controllers/
src/http/middleware/ →  app/Http/Middleware/
src/models/          →  app/Models/
src/routes/          →  routes/
src/config/          →  config/
src/lib.rs, main.rs  →  bootstrap/
```

Only the files move. Your code, the framework and its upgrades stay exactly as they are. It also adds `laravel make:model`, `make:controller`, `make:request` and `make:middleware`.

## Installation

```shell
cargo install cargo-laravel-structure
```

Requires Rust 1.85 or newer.

## Usage

Create your application, then run the tool inside it:

```shell
laravel new example-app --rust
cd example-app
cargo laravel-structure
```

To see what would change without changing anything:

```shell
cargo laravel-structure --dry-run
```

That's it. Keep using `laravel dev`, `laravel migrate` and `cargo add` as before.

## Database

Set up the database in `.env` the way you do in Laravel PHP:

```dotenv
DB_CONNECTION=mysql
DB_HOST=127.0.0.1
DB_PORT=3306
DB_DATABASE=example_app
DB_USERNAME=root
DB_PASSWORD=secret
```

Then run the tool:

```shell
cargo laravel-structure
```

Laravel for Rust reads a single `DATABASE_URL` and compiles one database driver. The tool builds that URL from your `DB_*` values, encoding special characters such as `@` in the password, and turns on the matching driver in `Cargo.toml`:

| `DB_CONNECTION` | Driver feature | `DATABASE_URL` |
|---|---|---|
| `mysql`, `mariadb` | `database-mysql` | `mysql://root:secret@127.0.0.1:3306/example_app` |
| `pgsql`, `postgres` | `database-postgres` | `postgres://root:secret@127.0.0.1:5432/example_app` |
| `sqlite` | `database-sqlite` | `sqlite://database/database.sqlite?mode=rwc` |

Changed the database? Edit the `DB_*` values and run `cargo laravel-structure` again.

If the database runs in Docker, `DB_HOST` must be an address your machine can reach, such as `127.0.0.1` with a published port. The container's name only works from inside Docker.

## Commands

Use the `laravel` command where you used `php artisan`:

| Laravel PHP | Laravel for Rust |
|---|---|
| `php artisan serve` | `laravel serve` |
| `composer run dev` | `laravel dev` (server, queue and Vite together) |
| `php artisan migrate` | `laravel migrate` |
| `php artisan migrate:fresh` | `laravel migrate:fresh` |
| `php artisan migrate:fresh --seed` | `laravel migrate:fresh --seed` |
| `php artisan db:seed` | `laravel db:seed` |
| `php artisan migrate:status` | `laravel migrate:status` |
| `php artisan make:migration create_posts_table` | `laravel make:migration create_posts_table` |
| `php artisan make:model Post` | `laravel make:model Post` ¹ |
| `php artisan make:controller PostController` | `laravel make:controller PostController` ¹ |
| `php artisan make:request StorePostRequest` | `laravel make:request StorePostRequest` ¹ |
| `php artisan make:middleware EnsureTokenIsValid` | `laravel make:middleware EnsureTokenIsValid` ¹ |
| `php artisan route:list` | `laravel route:list` |
| `php artisan queue:work` | `laravel queue:work` |
| `php artisan test` | `cargo test` |
| `composer require vendor/package` | `cargo add package` |

¹ Added by this package. `cargo laravel-structure` installs them in your application, in `app/Console/Commands/`, where Laravel keeps an application's own commands. Each one creates the file in its Laravel folder and registers it in the folder's `mod.rs`, so it compiles right away:

| Command | Creates | Use it as |
|---|---|---|
| `make:model Post` | `app/Models/Post.rs` | `crate::models::Post` |
| `make:controller PostController` | `app/Http/Controllers/PostController.rs` | `post_controller::index` |
| `make:controller Api/UserController` | `app/Http/Controllers/Api/UserController.rs` | `crate::http::controllers::api::user_controller` |
| `make:request StorePostRequest` | `app/Http/Requests/StorePostRequest.rs` | `crate::http::requests::StorePostRequest` |
| `make:middleware EnsureTokenIsValid` | `app/Http/Middleware/EnsureTokenIsValid.rs` | `crate::http::middleware::ensure_token_is_valid` |

Run `laravel list` to see every command.

## The new structure

| Before | After |
|---|---|
| `src/http/handlers/` | `app/Http/Controllers/` |
| `src/http/middleware/` | `app/Http/Middleware/` |
| `src/models/` | `app/Models/` |
| `src/console/` | `app/Console/` |
| `src/events/`, `src/listeners/` | `app/Events/`, `app/Listeners/` |
| `src/support/` | `app/Support/` |
| `src/<anything>/` (services, jobs, mail, ...) | `app/<Anything>/` |
| `src/routes/` | `routes/` |
| `src/config/` | `config/` |
| `src/app.rs`, `src/lib.rs`, `src/main.rs`, `src/testing.rs` | `bootstrap/` |
| `database/`, `resources/`, `storage/`, `tests/` | unchanged |

Folders and files under `app/` follow Laravel's naming: `src/http/handlers/user_controller.rs` becomes `app/Http/Controllers/UserController.rs`, and `src/http/handlers/api/` becomes `app/Http/Controllers/Api/`.

The `handlers` module is renamed to `controllers`, so your code reads like Laravel:

```rust
use crate::http::controllers::welcome;
```

## What the tool changes

- **Moves every file** below `src/` to its new place. Files you added yourself move too, by the same rules.
- **Writes `#[path]` attributes** where modules are declared, starting with `bootstrap/lib.rs`, so Rust finds every module in its new place. The module names stay the same, so `crate::models::User` and `app::models::User` keep working.
- **Updates `crate::http::handlers`** to `crate::http::controllers` everywhere: in `use` statements, inside macros and in your tests.
- **Updates relative paths** in `include_str!`, `include_bytes!` and `include!`.
- **Updates `Cargo.toml`**: `[lib] path = "bootstrap/lib.rs"` and `[[bin]] path = "bootstrap/main.rs"`. The library keeps its name, `app`.
- **Updates `package.json`** so `laravel dev` restarts the server when files in `app/`, `bootstrap/`, `config/` or `routes/` change.
- **Updates paths in Markdown files** such as `AGENTS.md`, so the docs and AI agents describe the new structure.
- **Adds the `make:*` commands** in `app/Console/Commands/`. Running the tool again updates them, unless you removed their `Generated by cargo-laravel-structure` line to keep your own changes.
- **Sets up the database** from the `DB_*` values in `.env`: writes `DATABASE_URL` in `.env` and turns on the matching driver in `Cargo.toml`. See [Database](#database).

## Safety

- **See before you change.** `--dry-run` lists every change without making it.
- **It checks the result.** After the move, the tool runs `cargo check --all-targets`. If the build fails, it puts every file back exactly as it was.
- **Running it again is safe.** On a project that already uses the structure, it only updates the database settings and the `make:*` commands.
- **It stops on what it doesn't understand**, such as `src/bin/` or a `mod name;` inside an inline module, before changing anything.

## Options

| Option | Description |
|---|---|
| `--dry-run` | Show what would change without changing anything. |
| `--path <DIR>` | Run on another folder instead of the current one. |
| `--no-check` | Skip `cargo check` after the move. |

## Upgrading Laravel

The tool only moves your files and points Rust at them with `#[path]`, a plain Rust feature. It doesn't patch or wrap the framework, so `cargo update` and new Laravel releases work as usual.

## Contributing

Every rule lives in [`src/rules.rs`](src/rules.rs). To move another folder or rename another module, add one line there:

```rust
DirRule { from: "http/handlers", to: "app/Http/Controllers", case: Case::Pascal },
ModuleRename { parent: &["http"], from: "handlers", to: "controllers" },
```

Run the tests with `cargo test`. They convert the small project in `tests/fixtures/app`, then build and run it.

## Example: a full CRUD

[docs/CRUD.md](docs/CRUD.md) builds a complete posts API, from migration to routes, one command per file, with validation and every request and response. Keep it as your reference.

## License

MIT. See [LICENSE](LICENSE).
