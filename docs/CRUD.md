# CRUD reference: a posts API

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

## 1. Migration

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

## 2. Model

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

## 3. Form request for creating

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

## 4. Form request for updating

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

## 5. Controller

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

## 6. Routes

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

## 7. Try it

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
