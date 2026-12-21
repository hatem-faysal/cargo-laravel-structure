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

Only the files move. Your code, the framework and its upgrades stay exactly as they are.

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

The `laravel` command does what `php artisan` does:

| Laravel PHP | Laravel for Rust |
|---|---|
| `composer run dev` | `laravel dev` (server, queue and Vite together) |
| `php artisan serve` | `laravel serve` |
| `php artisan migrate` | `laravel migrate` |
| `php artisan migrate:fresh` | `laravel migrate:fresh` |
| `php artisan migrate:fresh --seed` | `laravel migrate:fresh --seed` |
| `php artisan db:seed` | `laravel db:seed` |
| `php artisan migrate:status` | `laravel migrate:status` |
| `php artisan make:migration create_posts_table` | `laravel make:migration create_posts_table` |
| `php artisan route:list` | `laravel route:list` |
| `php artisan queue:work` | `laravel queue:work` |
| `php artisan test` | `cargo test` |
| `composer require vendor/package` | `cargo add package` |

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
- **Sets up the database** from the `DB_*` values in `.env`: writes `DATABASE_URL` in `.env` and turns on the matching driver in `Cargo.toml`. See [Database](#database).

## Safety

- **See before you change.** `--dry-run` lists every change without making it.
- **It checks the result.** After the move, the tool runs `cargo check --all-targets`. If the build fails, it puts every file back exactly as it was.
- **Running it again is safe.** On a project that already uses the structure, it only updates the database settings when you changed them.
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

## Example: a posts API

A table, a model, a controller and two routes, the Laravel way. Run these inside your structured application.

**1. Migration.** Create it:

```shell
laravel make:migration create_posts_table
```

Then add the columns in `database/migrations/<date>_create_posts_table.rs`:

```rust
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.string("title");
            table.text("body");
            table.timestamps();
        })
        .await
}
```

And run it:

```shell
laravel migrate
```

**2. Model.** Create `app/Models/Post.rs`:

```rust
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Post {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

Register it in `app/Models/mod.rs`:

```rust
#[path = "Post.rs"]
mod post;

pub use post::Post;
```

**3. Controller.** Create `app/Http/Controllers/PostController.rs`. `StorePost` is the form request: it validates the input before `store` runs.

```rust
use laravel::model::create;
use laravel::prelude::*;

use crate::models::Post;

#[laravel::input(fills = Post)]
#[validate(anyone)]
pub struct StorePost {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
}

pub async fn index() -> laravel::Result<Json<Vec<Post>>> {
    let posts = Post::query().latest(Post::created_at).get().await?;

    Ok(Json(posts))
}

pub async fn store(Valid(input): Valid<StorePost>) -> laravel::Result<Json<Post>> {
    let post = create!(Post { ..input }).await?;

    Ok(Json(post))
}
```

Register it in `app/Http/Controllers/mod.rs`:

```rust
#[path = "PostController.rs"]
pub mod post_controller;
```

**4. Routes.** In `routes/api.rs`:

```rust
use crate::http::controllers::post_controller;

pub fn routes(route: &mut Router) {
    route.get("/posts", post_controller::index);
    route.post("/posts", post_controller::store);
}
```

**5. Try it.** Start the server with `laravel serve`, then:

```shell
curl -X POST http://localhost:8000/api/posts \
  -H "Content-Type: application/json" -H "Accept: application/json" \
  -d '{"title": "Hello", "body": "My first post"}'

curl http://localhost:8000/api/posts
```

Send an empty title and you get Laravel's validation errors:

```json
{"message": "The title field is required. (and 1 more error)", "errors": {"title": ["The title field is required."], "body": ["The body field is required."]}}
```

## License

MIT. See [LICENSE](LICENSE).
