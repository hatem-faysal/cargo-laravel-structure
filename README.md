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

## Getting started

### The first time

1. Create the application:

   ```shell
   laravel new example-app --rust
   cd example-app
   ```

2. Move it into the Laravel structure:

   ```shell
   cargo laravel-structure
   ```

   To see what would change first, without changing anything, run `cargo laravel-structure --dry-run`.

3. Set the database. A new application's `.env` comes with Postgres:

   ```dotenv
   DB_CONNECTION=postgres
   DATABASE_URL=postgres://postgres@127.0.0.1/laravel
   ```

   Replace those two lines with your database, the way you write it in Laravel PHP. For MySQL:

   ```dotenv
   DB_CONNECTION=mysql
   DB_HOST=127.0.0.1
   DB_PORT=3306
   DB_DATABASE=example_app
   DB_USERNAME=root
   DB_PASSWORD=secret
   ```

   Then run the tool again:

   ```shell
   cargo laravel-structure
   ```

   It adds the `DATABASE_URL` line for you, under your `DB_*` lines, and turns on MySQL in `Cargo.toml`:

   ```dotenv
   DATABASE_URL="mysql://root:secret@127.0.0.1:3306/example_app"
   ```

   Create the database (`example_app` here) in MySQL first if it doesn't exist. For Postgres or SQLite, see [Database](#database).

4. Install the frontend packages:

   ```shell
   npm install
   ```

5. Create the tables:

   ```shell
   laravel migrate
   ```

6. Start the application, then open http://127.0.0.1:8000:

   ```shell
   laravel dev
   ```

### Every time after that

Start the application:

```shell
laravel dev
```

`laravel dev` runs the server, the queue and Vite together, and restarts the server when you save a file. Stop it with `Ctrl+C`.

### After a change

| You changed | Run |
|---|---|
| Rust code in `app/`, `routes/`, `config/` | nothing: `laravel dev` restarts by itself |
| Added a migration | `laravel migrate` |
| Edited a migration that already ran | `laravel migrate:fresh` (deletes all data) |
| `DB_*` in `.env` | `cargo laravel-structure`, then restart `laravel dev` |
| Anything else in `.env` | restart `laravel dev` |
| `package.json` | `npm install`, then restart `laravel dev` |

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

A complete create, read, update and delete API in Laravel for Rust, built the Laravel way, one command per file. Every file below was run and tested.

It assumes an application created with `laravel new example-app --rust` and structured with `cargo laravel-structure`.

| Step | Command | File |
|---|---|---|
| 1 | `laravel make:migration create_posts_table` | `database/migrations/<date>_create_posts_table.rs` |
| 2 | `laravel make:model Post` | `app/Models/Post.rs` |
| 3 | `laravel make:request StorePostRequest` | `app/Http/Requests/StorePostRequest.rs` |
| 4 | `laravel make:request UpdatePostRequest` | `app/Http/Requests/UpdatePostRequest.rs` |
| 5 | `laravel make:controller PostController` | `app/Http/Controllers/PostController.rs` |
| 6 | edit by hand | `routes/api.rs` |

The `make:*` commands also register each new file in its folder's `mod.rs`, so you never edit a `mod.rs` yourself.

### 1. Migration

```shell
laravel make:migration create_posts_table
```

`database/migrations/<date>_create_posts_table.rs`:

```rust
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.string("title");
            table.text("body");
            table.boolean("published").default(false);
            table.timestamps();
        })
        .await
}
```

Run it:

```shell
laravel migrate
```

Changed a migration that already ran on your machine? Rebuild the database with `laravel migrate:fresh`. It drops every table.

### 2. Model

```shell
laravel make:model Post
```

`app/Models/Post.rs`: one field per column, with the column's name.

```rust
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Post {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub published: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

The model's table is the plural of its name: `Post` reads `posts`.

### 3. Form request for creating

```shell
laravel make:request StorePostRequest
```

`app/Http/Requests/StorePostRequest.rs`: the fields the client sends, and their rules. A request that breaks a rule never reaches the controller; the client gets a `422` with the errors.

```rust
#[laravel::input]
#[validate(anyone)]
pub struct StorePostRequest {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
    pub published: Option<bool>,
}
```

`#[validate(anyone)]` lets anyone send it, like `authorize()` returning `true` in Laravel PHP. Use `#[validate(authenticated)]` for signed-in users only.

`Option<bool>` makes a field optional.

### 4. Form request for updating

```shell
laravel make:request UpdatePostRequest
```

`app/Http/Requests/UpdatePostRequest.rs`:

```rust
#[laravel::input]
#[validate(anyone)]
pub struct UpdatePostRequest {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
    pub published: bool,
}
```

### 5. Controller

```shell
laravel make:controller PostController
```

`app/Http/Controllers/PostController.rs`: one function per action, named like Laravel's resource actions.

```rust
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::requests::{StorePostRequest, UpdatePostRequest};
use crate::models::Post;

/// GET /api/posts
pub async fn index() -> laravel::Result<Json<Vec<Post>>> {
    let posts = Post::query().latest(Post::created_at).get().await?;

    Ok(Json(posts))
}

/// POST /api/posts
pub async fn store(Valid(input): Valid<StorePostRequest>) -> laravel::Result<Json<Post>> {
    let post = create!(Post {
        title: input.title,
        body: input.body,
        published: input.published.unwrap_or(false),
    })
    .await?;

    Ok(Json(post))
}

/// GET /api/posts/{post}
pub async fn show(post: Post) -> Json<Post> {
    Json(post)
}

/// PUT /api/posts/{post}
pub async fn update(mut post: Post, Valid(input): Valid<UpdatePostRequest>) -> laravel::Result<Json<Post>> {
    update!(post {
        title: input.title,
        body: input.body,
        published: input.published,
    })
    .await?;

    Ok(Json(post))
}

/// DELETE /api/posts/{post}
pub async fn destroy(post: Post) -> laravel::Result<Json<Value>> {
    post.delete().await?;

    Ok(Json(json!({ "message": "Post deleted." })))
}
```

How it reads, coming from Laravel PHP:

| Laravel PHP | Laravel for Rust |
|---|---|
| `Post::latest()->get()` | `Post::query().latest(Post::created_at).get().await?` |
| `Post::create([...])` | `create!(Post { ... }).await?` |
| `$post->update([...])` | `update!(post { ... }).await?` |
| `$post->delete()` | `post.delete().await?` |
| `show(Post $post)` (route model binding) | `show(post: Post)`; a missing id returns `404` |
| `store(StorePostRequest $request)` | `store(Valid(input): Valid<StorePostRequest>)` |
| `return response()->json($post)` | `Json(post)` |

### 6. Routes

`routes/api.rs`. Every route here starts with `/api`.

```rust
use laravel::prelude::*;

use crate::http::controllers::post_controller;

pub fn routes(route: &mut Router) {
    route.get("/posts", post_controller::index);
    route.post("/posts", post_controller::store);
    route.get("/posts/{post}", post_controller::show);
    route.put("/posts/{post}", post_controller::update);
    route.delete("/posts/{post}", post_controller::destroy);
}
```

`{post}` loads the `Post` with that id, like route model binding. Check the routes with `laravel route:list`.

### 7. Try it

```shell
laravel serve
```

In another terminal:

```shell
# Create
curl -X POST http://localhost:8000/api/posts \
  -H "Content-Type: application/json" -H "Accept: application/json" \
  -d '{"title": "Hello", "body": "First post"}'

# List
curl http://localhost:8000/api/posts

# Show
curl http://localhost:8000/api/posts/1

# Update
curl -X PUT http://localhost:8000/api/posts/1 \
  -H "Content-Type: application/json" -H "Accept: application/json" \
  -d '{"title": "Hello again", "body": "Edited", "published": true}'

# Delete
curl -X DELETE http://localhost:8000/api/posts/1 -H "Accept: application/json"
```

What you get back:

| Request | Status | Body |
|---|---|---|
| Create | `200` | `{"id": 1, "title": "Hello", "body": "First post", "published": false, "created_at": "...", "updated_at": "..."}` |
| Create with an empty title | `422` | `{"message": "The title field is required. (and 1 more error)", "errors": {"title": ["The title field is required."], "body": ["The body field is required."]}}` |
| List | `200` | `[{"id": 1, ...}]` |
| Show | `200` | `{"id": 1, ...}` |
| Update | `200` | `{"id": 1, "title": "Hello again", "published": true, ...}` |
| Delete | `200` | `{"message": "Post deleted."}` |
| Show a deleted post | `404` | `{"message": "Not Found"}` |

## License

MIT. See [LICENSE](LICENSE).
