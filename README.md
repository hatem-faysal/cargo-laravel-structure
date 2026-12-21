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

Only the files move. Your code, the framework and its upgrades stay exactly as they are. It also gives you `artisan make:model`, `make:controller`, `make:request` and `make:middleware`.

## Installation

```shell
cargo install cargo-laravel-structure
```

This installs two commands: `cargo laravel-structure` and `artisan`.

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

## Commands: `artisan`

The package also installs `artisan`, so you type the commands you know from `php artisan`:

| Laravel PHP | Laravel for Rust |
|---|---|
| `php artisan make:model Post -mc` | `artisan make:model Post -mc` |
| `php artisan make:controller PostController` | `artisan make:controller PostController` |
| `php artisan make:controller PostController --model=Post` | `artisan make:controller PostController --model Post` |
| `php artisan make:request StorePostRequest` | `artisan make:request StorePostRequest` |
| `php artisan make:middleware EnsureTokenIsValid` | `artisan make:middleware EnsureTokenIsValid` |
| `php artisan make:migration create_posts_table` | `artisan make:migration create_posts_table` |
| `php artisan serve` | `artisan serve` |
| `php artisan migrate` | `artisan migrate` |
| `php artisan migrate:fresh --seed` | `artisan migrate:fresh --seed` |
| `php artisan db:seed` | `artisan db:seed` |
| `php artisan route:list` | `artisan route:list` |
| `php artisan queue:work` | `artisan queue:work` |
| `php artisan test` | `artisan test` |
| `composer run dev` | `laravel dev` |
| `composer require vendor/package` | `cargo add package` |

The `make:model`, `make:controller`, `make:request` and `make:middleware` commands create the file in its Laravel folder **and register it** in the folder's `mod.rs`, so it compiles right away:

| Command | Creates | Use it as |
|---|---|---|
| `make:model Post` | `app/Models/Post.rs` | `crate::models::Post` |
| `make:model Post -m` | + `database/migrations/<date>_create_posts_table.rs` | |
| `make:model Post -c` | + `app/Http/Controllers/PostController.rs` with `index` and `show` | `post_controller::index` |
| `make:controller Api/UserController` | `app/Http/Controllers/Api/UserController.rs` | `crate::http::controllers::api::user_controller` |
| `make:request StorePostRequest` | `app/Http/Requests/StorePostRequest.rs` | `crate::http::requests::StorePostRequest` |
| `make:middleware EnsureTokenIsValid` | `app/Http/Middleware/EnsureTokenIsValid.rs` | `crate::http::middleware::ensure_token_is_valid` |

Every other command, such as `migrate` or `serve`, runs through the `laravel` command. Run `artisan list` to see them all.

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

A table, a model, a controller, a form request and three routes, the Laravel way. Run these inside your structured application.

**1. Model, migration and controller** in one command:

```shell
artisan make:model Post -mc
```

```text
Model [app/Models/Post.rs] created successfully.
Controller [app/Http/Controllers/PostController.rs] created successfully.
Migration created at `database/migrations/2026_12_21_143209_create_posts_table.rs`.
```

**2. Columns.** Add them to the migration:

```rust
tx.schema()
    .create("posts", |table| {
        table.id();
        table.string("title");
        table.text("body");
        table.timestamps();
    })
    .await
```

And to the model, `app/Models/Post.rs`:

```rust
#[model]
pub struct Post {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

Then run the migration:

```shell
artisan migrate
```

**3. Form request.** It validates the input before the controller runs:

```shell
artisan make:request StorePostRequest
```

Set its fields in `app/Http/Requests/StorePostRequest.rs`:

```rust
#[laravel::input]
#[validate(anyone)]
pub struct StorePostRequest {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
}
```

**4. Controller.** `app/Http/Controllers/PostController.rs` already has `index` and `show`. Add `store`:

```rust
use laravel::model::create;
use laravel::prelude::*;

use crate::http::requests::StorePostRequest;
use crate::models::Post;

// index and show, generated by make:model -c ...

/// POST /posts
pub async fn store(Valid(input): Valid<StorePostRequest>) -> laravel::Result<Json<Post>> {
    let post = create!(Post { title: input.title, body: input.body }).await?;

    Ok(Json(post))
}
```

**5. Routes.** In `routes/api.rs`:

```rust
use crate::http::controllers::post_controller;

pub fn routes(route: &mut Router) {
    route.get("/posts", post_controller::index);
    route.post("/posts", post_controller::store);
    route.get("/posts/{post}", post_controller::show);
}
```

**6. Try it.** Start the server with `artisan serve`, then:

```shell
curl -X POST http://localhost:8000/api/posts \
  -H "Content-Type: application/json" -H "Accept: application/json" \
  -d '{"title": "Hello", "body": "My first post"}'

curl http://localhost:8000/api/posts
curl http://localhost:8000/api/posts/1
```

Send an empty body and you get Laravel's validation errors:

```json
{"message": "The title field is required. (and 1 more error)", "errors": {"title": ["The title field is required."], "body": ["The body field is required."]}}
```

## License

MIT. See [LICENSE](LICENSE).
