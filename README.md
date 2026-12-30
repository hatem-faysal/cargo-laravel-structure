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

3. Set the database in `.env`. A new application comes with:

   ```dotenv
   DB_CONNECTION=postgres
   DATABASE_URL=postgres://postgres@127.0.0.1/laravel
   ```

   Replace those two lines with your database, as in Laravel PHP. For MySQL:

   ```dotenv
   DB_CONNECTION=mysql
   DB_HOST=127.0.0.1
   DB_PORT=3306
   DB_DATABASE=example_app
   DB_USERNAME=root
   DB_PASSWORD=secret
   ```

   Then run the tool again, so it turns on the MySQL driver:

   ```shell
   cargo laravel-structure
   ```

   Create the database (`example_app` here) in MySQL first if it doesn't exist.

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
| Want to undo the last `laravel migrate` | `laravel migrate:rollback` |
| Edited a migration that already ran | `laravel migrate:rollback`, then `laravel migrate` |
| `DB_CONNECTION` in `.env` | `cargo laravel-structure`, then restart `laravel dev` |
| Anything else in `.env` | restart `laravel dev` |
| `package.json` | `npm install`, then restart `laravel dev` |

## Database

Set the database in `.env` as in Laravel PHP:

```dotenv
DB_CONNECTION=mysql
DB_HOST=127.0.0.1
DB_PORT=3306
DB_DATABASE=example_app
DB_USERNAME=root
DB_PASSWORD=secret
```

| Database | `DB_CONNECTION` | Default `DB_PORT` |
|---|---|---|
| MySQL | `mysql` | `3306` |
| MariaDB | `mariadb` | `3306` |
| Postgres | `pgsql` | `5432` |
| SQLite | `sqlite` (`DB_DATABASE` is the file, `database/database.sqlite` by default) | |

After you change `DB_CONNECTION`, run the tool, so it turns on the matching driver in `Cargo.toml`:

```shell
cargo laravel-structure
```

The tool also replaces `config/database.rs` with one that reads these values, as `config/database.php` does in Laravel PHP. It leaves that file alone if you changed it.

If the database runs in Docker, `DB_HOST` must be an address your machine can reach, such as `127.0.0.1` with a published port. The container's name only works from inside Docker.

## Commands

Use the `laravel` command where you used `php artisan`:

| Laravel PHP | Laravel for Rust |
|---|---|
| `php artisan serve` | `laravel serve` |
| `composer run dev` | `laravel dev` (server, queue and Vite together) |
| `php artisan migrate` | `laravel migrate` |
| `php artisan migrate:rollback` | `laravel migrate:rollback` ¹ |
| `php artisan migrate:rollback --step=2` | `laravel migrate:rollback --step=2` ¹ |
| `php artisan migrate:fresh` | `laravel migrate:fresh` |
| `php artisan migrate:fresh --seed` | `laravel migrate:fresh --seed` |
| `php artisan db:seed` | `laravel db:seed` |
| `php artisan migrate:status` | `laravel migrate:status` |
| `php artisan make:migration create_posts_table` | `laravel make:migration create_posts_table` ¹ |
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
| `make:migration create_posts_table` | `database/migrations/<date>_create_posts_table.rs`, with `migrate` and `rollback` | `laravel migrate` |

### Rollback

`laravel migrate:rollback` works as in Laravel PHP. Laravel for Rust's migrations only run forward, and it refuses a function named `down`, so this package names it `rollback`:

| Laravel PHP | Laravel for Rust |
|---|---|
| `public function up(): void` | `pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()>` |
| `public function down(): void` | `pub async fn rollback(tx: &mut Transaction<'_>) -> laravel::Result<()>` |
| `Schema::dropIfExists('posts')` | `tx.schema().drop_if_exists("posts").await` |

`laravel make:migration` writes both, the way `php artisan make:migration` writes `up` and `down`. For example, `add_phone_to_users_table`, once you fill it in:

```rust
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("phone").nullable();
        })
        .await
}

pub async fn rollback(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.drop_column("phone");
        })
        .await
}
```

```shell
laravel migrate                      # adds phone, in a new batch
laravel migrate:rollback             # removes it: rolls back the last batch
laravel migrate:rollback --step=2    # rolls back the last 2 migrations
laravel migrate:rollback --batch=3   # rolls back batch 3
laravel migrate                      # runs the rolled-back migrations again
```

| Option | Does |
|---|---|
| `--step=N` | Rolls back the last N migrations |
| `--batch=N` | Rolls back the migrations of batch N |
| `--database=NAME` | Uses that connection |
| `--force` | Runs in production without asking |

One difference from Laravel PHP: if a migration to roll back has no `rollback` function, Laravel PHP forgets that it ran and leaves its tables, so the next `migrate` fails. This package rolls back nothing instead, and lists the migrations that need a `rollback` function.

The migrations `laravel new` writes (`users`, `sessions`, `cache`, `jobs`) get their `rollback` when you run `cargo laravel-structure`, as long as you haven't changed them. The command finds the `rollback` functions when the app builds, through `bootstrap/rollbacks.rs`, which `build.rs` runs.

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
- **Adds the `make:*` commands and `migrate:rollback`** in `app/Console/Commands/`. Running the tool again updates them, unless you edited them. For `migrate:rollback`, it also adds `bootstrap/rollbacks.rs`, runs it from `build.rs`, puts `migrations!` in `bootstrap/app.rs` inside a module, and adds `rollback` to the migrations `laravel new` wrote. See [Rollback](#rollback).
- **Sets up the database**: `config/database.rs` reads `DB_HOST`, `DB_DATABASE` and the other `DB_*` values from `.env`, and `Cargo.toml` turns on the driver that matches `DB_CONNECTION`. See [Database](#database).

## Safety

- **See before you change.** `--dry-run` lists every change and prints its diff, without making it.
- **Safe to run twice.** A second run finds nothing to do. `laravel make:controller PostController` on a controller that already exists changes nothing: it stops and prints the difference from a new one.
- **Your edits are kept.** The files the tool installs (`config/database.rs`, `app/Console/Commands/`) end with a checksum. If you edited one, the next run keeps it and prints what the update would change. To take the update, delete the file and run the tool again.
- **It checks the result.** After the move, the tool runs `cargo check --all-targets`. If the build fails, it puts every file back exactly as it was.
- **Running it again is safe.** On a project that already uses the structure, it only updates the database settings and the `make:*` commands.
- **It only runs on a Laravel for Rust project**, one that depends on `laravel-rust`.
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

pub async fn rollback(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().drop_if_exists("posts").await
}
```

Run it:

```shell
laravel migrate
```

Changed a migration that already ran on your machine? Undo it with `laravel migrate:rollback`, then run `laravel migrate` again. Or rebuild the whole database with `laravel migrate:fresh`, which drops every table.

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

## Docker

A complete example, step by step: a new application running in Docker with its own MySQL, where the server restarts when you save a file.

### 1. Create the application

```shell
laravel new example-app --rust
cd example-app
cargo laravel-structure
```

### 2. Add `Dockerfile`

Create `Dockerfile` in the application folder. It has two targets: `dev`, which runs your code with `laravel dev`, and `production`, for your server. If your application isn't called `example-app`, change `example-app` in the `COPY --from=builder` line to the `name` in `Cargo.toml`.

```dockerfile
# ---------- dev ----------
FROM rust:1-bookworm AS dev

COPY --from=node:22-bookworm-slim /usr/local/bin/node /usr/local/bin/node
COPY --from=node:22-bookworm-slim /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s /usr/local/lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -s /usr/local/lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx

# Run as your user (1000), so files that `laravel make:*` creates belong to you.
RUN useradd --uid 1000 --create-home dev \
    && mkdir -p /home/dev/.cargo /home/dev/target \
    && chown -R dev:dev /home/dev
ENV CARGO_HOME=/home/dev/.cargo \
    CARGO_TARGET_DIR=/home/dev/target \
    PATH=/usr/local/cargo/bin:$PATH

# `laravel dev` runs the server, the queue and Vite. Every other `laravel` command runs the
# application's own commands: `laravel migrate`, `laravel make:model Post`, ...
RUN printf '%s\n' '#!/bin/sh' \
    'if [ "$1" = dev ] && [ "$$" != 1 ]; then' \
    '  echo "laravel dev is already running: the container started it. See docker compose logs -f"; exit 0' \
    'fi' \
    'if [ "$1" = dev ]; then' \
    '  exec npx concurrently --kill-others --names server,queue,vite "npm run dev:server" "npm run dev:queue" "npm run dev:vite -- --host 0.0.0.0"' \
    'fi' \
    'exec cargo run --quiet -- "$@"' > /usr/local/bin/laravel \
    && chmod +x /usr/local/bin/laravel

USER dev
WORKDIR /app
EXPOSE 8000 5173
CMD ["laravel", "dev"]

# ---------- production ----------
FROM node:22-bookworm-slim AS assets
WORKDIR /src
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
RUN npm run build

FROM rust:1-bookworm AS builder
WORKDIR /src
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim AS production
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl tzdata \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /src/target/release/example-app /app/server
COPY --from=assets /src/public /app/public
COPY resources /app/resources
COPY storage /app/storage
RUN printf '#!/bin/sh\nexec /app/server "$@"\n' > /usr/local/bin/laravel && chmod +x /usr/local/bin/laravel
EXPOSE 8000
CMD ["/app/server", "serve", "--host", "0.0.0.0", "--port", "8000"]
```

### 3. Add `docker-compose.yml`

Create `docker-compose.yml`: the application, and a MySQL database.

```yaml
services:
  app:
    build:
      context: .
      target: dev
    container_name: example_app
    env_file:
      - .env
    environment:
      SERVER_HOST: 0.0.0.0
      SERVER_PORT: 8000
    volumes:
      - .:/app
      - cargo:/home/dev/.cargo
      - target:/home/dev/target
    ports:
      - "127.0.0.1:8000:8000"
      - "127.0.0.1:5173:5173"
    depends_on:
      - mysql
    restart: unless-stopped

  mysql:
    image: mysql:8.0
    environment:
      MYSQL_DATABASE: example_app
      MYSQL_USER: example
      MYSQL_PASSWORD: secret
      MYSQL_ROOT_PASSWORD: secret
    volumes:
      - mysql:/var/lib/mysql
    restart: unless-stopped

volumes:
  cargo:
  target:
  mysql:
```

### 4. Add `.dockerignore`

Create `.dockerignore`, so the build doesn't copy what it rebuilds itself:

```text
target
node_modules
public/build
public/hot
.env
.git
```

### 5. Set the database in `.env`

Replace the two `DB_CONNECTION` and `DATABASE_URL` lines with the database from `docker-compose.yml`. `DB_HOST` is the service's name, `mysql`:

```dotenv
DB_CONNECTION=mysql
DB_HOST=mysql
DB_PORT=3306
DB_DATABASE=example_app
DB_USERNAME=example
DB_PASSWORD=secret
```

Then run the tool, so it turns on the MySQL driver:

```shell
cargo laravel-structure
```

### 6. Edit `vite.config.ts`

Add the `hmr` line under `server`, so the browser loads Vite from `localhost`:

```ts
server: {
    host: 'localhost',
    hmr: { host: 'localhost' },
    // ...
},
```

### 7. Start it

```shell
docker compose up -d
```

The first time, this builds the image and compiles the application, which takes a few minutes. Watch it with:

```shell
docker compose logs -f app
```

It's ready when you see `Server running at http://0.0.0.0:8000`.

### 8. Create the tables

```shell
docker compose exec app laravel migrate
```

### 9. Open it

Open http://127.0.0.1:8000. Change a file in `app/` or `routes/` and save: the server restarts by itself.

### 10. Run commands

Any `laravel` command, from outside the container:

```shell
docker compose exec app laravel make:model Post
docker compose exec app laravel migrate:fresh
```

Or open a shell in the container and type them there:

```shell
docker compose exec app bash
laravel make:model Post
```

The files that `make:*` creates appear in your application folder. The container already runs `laravel dev`; don't run it again inside.

### 11. Stop it

```shell
docker compose down
```

Next time, `docker compose up -d` starts in seconds.

With the older Compose, write `docker-compose` instead of `docker compose`.

### Other setups

**Another port.** Change both numbers of the first port, and `SERVER_PORT`:

```yaml
    environment:
      SERVER_PORT: 8090
    ports:
      - "127.0.0.1:8090:8090"
```

**A database that already runs in Docker.** Leave out the `mysql` service and `depends_on`, and join that database's network instead. `DB_HOST` is then the database container's name:

```yaml
services:
  app:
    # ...
    networks:
      - my-network

networks:
  my-network:
    external: true
```

**Production.** Build the `production` target, which holds only the server and its files:

```shell
docker build -t example-app .
docker run -d --env-file .env -p 8000:8000 example-app
```

## Links

- [Laravexa](https://laravexa.com/): a software company.
- [Lighthouse ERP](https://lighthouse-erp.com/): an ERP system.

## License

MIT. See [LICENSE](LICENSE).
