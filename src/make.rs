//! The `make:*` generators that `cargo laravel-structure` installs in the application, at
//! `app/Console/Commands/Generator.rs`. They live in `templates/` and are tested here.

#[path = "../templates/Generator.rs"]
pub mod generator;

#[cfg(test)]
mod tests {
    use super::generator::*;
    use std::fs;
    use std::path::Path;

    fn project() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("bootstrap")).unwrap();
        fs::write(root.join("bootstrap/lib.rs"), "").unwrap();
        fs::create_dir_all(root.join("app/Models")).unwrap();
        fs::write(
            root.join("app/Models/mod.rs"),
            "#[path = \"User.rs\"]\nmod user;\n\npub use user::{User, UserFactory};\n",
        )
        .unwrap();
        fs::create_dir_all(root.join("app/Http/Controllers")).unwrap();
        fs::write(
            root.join("app/Http/mod.rs"),
            "#[path = \"Controllers/mod.rs\"]\npub mod controllers;\n#[path = \"Middleware/mod.rs\"]\npub mod middleware;\n",
        )
        .unwrap();
        fs::write(
            root.join("app/Http/Controllers/mod.rs"),
            "#[path = \"Welcome.rs\"]\npub mod welcome;\n",
        )
        .unwrap();
        dir
    }

    fn read(root: &Path, file: &str) -> String {
        fs::read_to_string(root.join(file)).unwrap()
    }

    #[test]
    fn names() {
        assert_eq!(snake_case("BlogPost"), "blog_post");
        assert_eq!(snake_case("HTTPClient"), "http_client");
        assert_eq!(migration_name("Category"), "create_categories_table");
        assert_eq!(migration_name("blog_post"), "create_blog_posts_table");
        assert_eq!(migration_name("Box"), "create_boxes_table");
        assert_eq!(migration_name("Day"), "create_days_table");
    }

    #[test]
    fn makes_a_model() {
        let dir = project();
        let made = model(dir.path(), "post").unwrap();
        assert_eq!(made.created, ["app/Models/Post.rs"]);
        assert!(read(dir.path(), "app/Models/Post.rs").contains("pub struct Post {"));
        assert_eq!(
            read(dir.path(), "app/Models/mod.rs"),
            "#[path = \"Post.rs\"]\nmod post;\n#[path = \"User.rs\"]\nmod user;\n\npub use post::Post;\npub use user::{User, UserFactory};\n"
        );
        assert!(
            model(dir.path(), "Post").is_err(),
            "an existing file is never overwritten"
        );
    }

    #[test]
    fn makes_controllers() {
        let dir = project();
        controller(dir.path(), "PostController", Some("Post")).unwrap();
        controller(dir.path(), "Api/UserController", None).unwrap();
        assert_eq!(
            read(dir.path(), "app/Http/Controllers/mod.rs"),
            "#[path = \"Api/mod.rs\"]\npub mod api;\n#[path = \"PostController.rs\"]\npub mod post_controller;\n#[path = \"Welcome.rs\"]\npub mod welcome;\n"
        );
        assert_eq!(
            read(dir.path(), "app/Http/Controllers/Api/mod.rs"),
            "#[path = \"UserController.rs\"]\npub mod user_controller;\n"
        );
        let posts = read(dir.path(), "app/Http/Controllers/PostController.rs");
        assert!(posts.contains("pub async fn show(post: Post) -> Json<Post>"));
    }

    #[test]
    fn makes_requests_and_middleware() {
        let dir = project();
        request(dir.path(), "StorePostRequest").unwrap();
        assert!(read(dir.path(), "app/Http/mod.rs").contains("#[path = \"Requests/mod.rs\"]\npub mod requests;\n"));
        assert_eq!(
            read(dir.path(), "app/Http/Requests/mod.rs"),
            "#[path = \"StorePostRequest.rs\"]\nmod store_post_request;\n\npub use store_post_request::StorePostRequest;\n"
        );

        fs::create_dir_all(dir.path().join("app/Http/Middleware")).unwrap();
        fs::write(
            dir.path().join("app/Http/Middleware/mod.rs"),
            "#[path = \"HandleInertiaRequests.rs\"]\nmod handle_inertia_requests;\n\nuse laravel::prelude::*;\n\npub use handle_inertia_requests::HandleInertiaRequests;\n",
        )
        .unwrap();
        middleware(dir.path(), "EnsureTokenIsValid").unwrap();
        let mod_rs = read(dir.path(), "app/Http/Middleware/mod.rs");
        assert!(mod_rs.contains(
            "#[path = \"EnsureTokenIsValid.rs\"]\nmod ensure_token_is_valid_middleware;\n#[path = \"HandleInertiaRequests.rs\"]"
        ));
        assert!(mod_rs.contains(
            "pub use ensure_token_is_valid_middleware::ensure_token_is_valid;\npub use handle_inertia_requests"
        ));
    }

    #[test]
    fn needs_the_structure() {
        let dir = tempfile::tempdir().unwrap();
        assert!(model(dir.path(), "Post").is_err());
    }

    #[test]
    fn migration_stubs_guess_the_table_like_laravel_for_rust() {
        use MigrationStub::{Alter, Blank, Create};
        let stub = |name: &str| MigrationStub::new(name, None, None);
        assert_eq!(stub("create_posts_table"), Create("posts".into()));
        assert_eq!(stub("create_posts"), Create("posts".into()));
        assert_eq!(stub("add_slug_to_posts_table"), Alter("posts".into()));
        assert_eq!(stub("remove_slug_from_posts"), Alter("posts".into()));
        assert_eq!(stub("add_index_in_blog_posts_table"), Alter("blog_posts".into()));
        assert_eq!(stub("backfill_slugs"), Blank);
        assert_eq!(MigrationStub::new("x", Some("tags"), None), Create("tags".into()));
        assert_eq!(
            MigrationStub::new("x", Some("tags"), Some("posts")),
            Alter("posts".into())
        );
    }

    #[test]
    fn migrations_get_a_rollback() {
        let dir = tempfile::tempdir().unwrap();
        let path = migration(dir.path(), "CreatePostsTable", None, None, "2026_01_02_030405").unwrap();
        assert_eq!(path, "database/migrations/2026_01_02_030405_create_posts_table.rs");
        let contents = std::fs::read_to_string(dir.path().join(&path)).unwrap();
        assert!(contents.contains(".create(\"posts\", |table| {"), "{contents}");
        assert!(contents.ends_with(
            "pub async fn rollback(tx: &mut Transaction<'_>) -> laravel::Result<()> {\n    tx.schema().drop_if_exists(\"posts\").await\n}\n"
        ));
        let again = migration(dir.path(), "create_posts_table", None, None, "2026_01_02_030405");
        assert!(again.unwrap_err().contains("failed to write"));
        assert!(migration(dir.path(), "bad-name", None, None, "t").is_err());
    }
}
