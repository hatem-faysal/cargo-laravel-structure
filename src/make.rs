//! `artisan make:*`: creates a file in its Laravel place and registers it, so it compiles at once.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::paths::pascal_case;

/// What a `make:*` command created or changed, relative to the project root.
#[derive(Debug, Default)]
pub struct Made {
    pub created: Vec<String>,
    pub updated: Vec<String>,
}

/// A module folder below the project root, with the module path code uses to reach it.
struct Place {
    dir: &'static str,
    module: &'static str,
}

const MODELS: Place = Place {
    dir: "app/Models",
    module: "crate::models",
};
const CONTROLLERS: Place = Place {
    dir: "app/Http/Controllers",
    module: "crate::http::controllers",
};
const MIDDLEWARE: Place = Place {
    dir: "app/Http/Middleware",
    module: "crate::http::middleware",
};
const REQUESTS: Place = Place {
    dir: "app/Http/Requests",
    module: "crate::http::requests",
};

pub fn ensure_structured(root: &Path) -> Result<()> {
    if !root.join("bootstrap/lib.rs").is_file() {
        bail!(
            "{} doesn't use the Laravel structure yet; run `cargo laravel-structure` first",
            root.display()
        );
    }
    Ok(())
}

/// `make:model Post`: `app/Models/Post.rs`, exported as `crate::models::Post`.
pub fn model(root: &Path, name: &str) -> Result<Made> {
    let (folders, class) = split_name(name)?;
    if !folders.is_empty() {
        bail!("put models directly in app/Models: use `{class}`, not `{name}`");
    }
    let body = format!(
        "use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct {class} {{
    pub id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}}
"
    );
    let mut made = Made::default();
    create_file(root, &MODELS, &[], &class, &body, Export::Type(&class), &mut made)?;
    Ok(made)
}

/// `make:controller PostController`, or `Api/PostController` for a subfolder.
/// With `model`, the controller lists and shows that model.
pub fn controller(root: &Path, name: &str, model: Option<&str>) -> Result<Made> {
    let (folders, class) = split_name(name)?;
    let body = match model {
        Some(model) => {
            let model = pascal_case(model);
            let var = snake_case(&model);
            let plural = plural(&var);
            format!(
                "use laravel::prelude::*;

use crate::models::{model};

/// GET /{plural}
pub async fn index() -> laravel::Result<Json<Vec<{model}>>> {{
    let {plural} = {model}::query().latest({model}::created_at).get().await?;

    Ok(Json({plural}))
}}

/// GET /{plural}/{{{var}}}
pub async fn show({var}: {model}) -> Json<{model}> {{
    Json({var})
}}
"
            )
        }
        None => "use laravel::prelude::*;

pub async fn index() -> Response {
    \"Hello from the controller\".into_response()
}
"
        .to_owned(),
    };
    let mut made = Made::default();
    create_file(root, &CONTROLLERS, &folders, &class, &body, Export::Module, &mut made)?;
    Ok(made)
}

/// `make:request StorePostRequest`: a form request in `app/Http/Requests`.
pub fn request(root: &Path, name: &str) -> Result<Made> {
    let (folders, class) = split_name(name)?;
    let body = format!(
        "#[laravel::input]
// Who may send this request: anyone, authenticated, or authorize(SomePolicy::method, route).
#[validate(anyone)]
pub struct {class} {{
    #[validate(required, max_length(255))]
    pub name: String,
}}
"
    );
    let mut made = Made::default();
    create_file(
        root,
        &REQUESTS,
        &folders,
        &class,
        &body,
        Export::Type(&class),
        &mut made,
    )?;
    Ok(made)
}

/// `make:middleware EnsureTokenIsValid`: `crate::http::middleware::ensure_token_is_valid`.
pub fn middleware(root: &Path, name: &str) -> Result<Made> {
    let (folders, class) = split_name(name)?;
    if !folders.is_empty() {
        bail!("put middleware directly in app/Http/Middleware: use `{class}`");
    }
    let function = snake_case(&class);
    let body = format!(
        "use laravel::http::{{Next, middleware}};
use laravel::prelude::*;

#[middleware]
pub async fn {function}(request: Request, next: Next) -> Response {{
    next.run(request).await
}}
"
    );
    let mut made = Made::default();
    create_file(
        root,
        &MIDDLEWARE,
        &[],
        &class,
        &body,
        Export::Function(&function),
        &mut made,
    )?;
    Ok(made)
}

/// `create_posts_table` for the model `Post`.
pub fn migration_name(model: &str) -> String {
    format!("create_{}_table", plural(&snake_case(&pascal_case(model))))
}

enum Export<'a> {
    /// `pub mod name;`, used as `controllers::name::index`.
    Module,
    /// `mod name; pub use name::Item;`, used as `models::Item`.
    Type(&'a str),
    /// `mod name_middleware; pub use name_middleware::name;`: the `#[middleware]` macro also
    /// defines `name` as a type, which would clash with a module of the same name.
    Function(&'a str),
}

fn create_file(
    root: &Path,
    place: &Place,
    folders: &[String],
    class: &str,
    body: &str,
    export: Export,
    made: &mut Made,
) -> Result<()> {
    ensure_structured(root)?;
    let mut dir = PathBuf::from(place.dir);
    ensure_module_dir(root, &dir, place, made)?;
    for folder in folders {
        let child = dir.join(folder);
        ensure_module_dir(root, &child, place, made)?;
        register(
            root,
            &dir.join("mod.rs"),
            &format!("{folder}/mod.rs"),
            &snake_case(folder),
            "pub ",
            None,
            made,
        )?;
        dir = child;
    }

    let file = dir.join(format!("{class}.rs"));
    if root.join(&file).exists() {
        bail!("{} already exists", file.display());
    }
    write(root, &file, body, &mut made.created)?;
    let module = match export {
        Export::Function(_) => format!("{}_middleware", snake_case(class)),
        _ => snake_case(class),
    };
    match export {
        Export::Module => register(
            root,
            &dir.join("mod.rs"),
            &format!("{class}.rs"),
            &module,
            "pub ",
            None,
            made,
        ),
        Export::Type(item) | Export::Function(item) => register(
            root,
            &dir.join("mod.rs"),
            &format!("{class}.rs"),
            &module,
            "",
            Some(item),
            made,
        ),
    }
}

/// Makes sure `dir/mod.rs` exists. A new top folder such as `app/Http/Requests` is also declared
/// in its parent module, e.g. `app/Http/mod.rs`.
fn ensure_module_dir(root: &Path, dir: &Path, place: &Place, made: &mut Made) -> Result<()> {
    let mod_rs = dir.join("mod.rs");
    if root.join(&mod_rs).exists() {
        return Ok(());
    }
    write(root, &mod_rs, "", &mut made.created)?;
    if dir == Path::new(place.dir) {
        let parent = dir.parent().context("module folder has no parent")?;
        let name = dir.file_name().and_then(|n| n.to_str()).context("bad folder name")?;
        let ident = place.module.rsplit("::").next().unwrap_or(name);
        let parent_mod = parent.join("mod.rs");
        if !root.join(&parent_mod).exists() {
            bail!("{} is missing; add `{}` by hand", parent_mod.display(), place.module);
        }
        register(root, &parent_mod, &format!("{name}/mod.rs"), ident, "pub ", None, made)?;
    }
    Ok(())
}

/// Adds `#[path = "file"] <vis>mod ident;` (and `pub use ident::item;`) to a `mod.rs`,
/// keeping the declarations sorted.
fn register(
    root: &Path,
    mod_rs: &Path,
    file: &str,
    ident: &str,
    vis: &str,
    item: Option<&str>,
    made: &mut Made,
) -> Result<()> {
    let path = root.join(mod_rs);
    let source = fs::read_to_string(&path).with_context(|| format!("could not read {}", mod_rs.display()))?;
    if source.lines().any(|line| {
        let line = line.trim();
        line == format!("mod {ident};") || line == format!("pub mod {ident};")
    }) {
        return Ok(());
    }

    let mut lines: Vec<String> = source.lines().map(str::to_owned).collect();
    let decl = [format!("#[path = \"{file}\"]"), format!("{vis}mod {ident};")];
    // Declarations are `#[path]` + `mod` pairs at the top of the file.
    let mut at = 0;
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index].trim();
        if line.starts_with("#[path") && index + 1 < lines.len() && is_mod(&lines[index + 1]) {
            if mod_ident(&lines[index + 1]) > ident {
                break;
            }
            index += 2;
            at = index;
        } else if is_mod(line) {
            if mod_ident(line) > ident {
                break;
            }
            index += 1;
            at = index;
        } else {
            break;
        }
    }
    lines.splice(at..at, decl);

    if let Some(item) = item {
        let export = format!("pub use {ident}::{item};");
        let uses: Vec<usize> = lines
            .iter()
            .enumerate()
            .filter(|(_, l)| l.starts_with("pub use "))
            .map(|(i, _)| i)
            .collect();
        match uses.iter().find(|&&i| lines[i].as_str() > export.as_str()) {
            Some(&i) => lines.insert(i, export),
            None => match uses.last() {
                Some(&last) => lines.insert(last + 1, export),
                None => {
                    let end = declarations_end(&lines);
                    lines.splice(end..end, [String::new(), export]);
                }
            },
        }
    }

    let mut out = lines.join("\n");
    out.push('\n');
    fs::write(&path, out).with_context(|| format!("could not write {}", mod_rs.display()))?;
    let shown = mod_rs.display().to_string();
    if !made.created.contains(&shown) && !made.updated.contains(&shown) {
        made.updated.push(shown);
    }
    Ok(())
}

fn is_mod(line: &str) -> bool {
    let line = line.trim();
    (line.starts_with("mod ") || line.starts_with("pub mod ")) && line.ends_with(';')
}

fn mod_ident(line: &str) -> &str {
    let line = line.trim().trim_start_matches("pub ").trim_start_matches("mod ");
    line.trim_end_matches(';')
}

fn declarations_end(lines: &[String]) -> usize {
    lines.iter().rposition(|l| is_mod(l)).map_or(0, |i| i + 1)
}

fn write(root: &Path, rel: &Path, body: &str, created: &mut Vec<String>) -> Result<()> {
    let path = root.join(rel);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(&path, body).with_context(|| format!("could not write {}", rel.display()))?;
    created.push(rel.display().to_string());
    Ok(())
}

/// `Api/PostController` → (["Api"], "PostController"); names become PascalCase.
fn split_name(name: &str) -> Result<(Vec<String>, String)> {
    let parts: Vec<String> = name
        .split(['/', '\\'])
        .filter(|part| !part.is_empty())
        .map(pascal_case)
        .collect();
    let Some((class, folders)) = parts.split_last() else {
        bail!("give a name, e.g. `Post`");
    };
    for part in &parts {
        if !part.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            || !part.chars().all(|c| c.is_ascii_alphanumeric())
        {
            bail!("`{name}` is not a valid name; use letters and digits, e.g. `Post`");
        }
    }
    Ok((folders.to_vec(), class.clone()))
}

/// `BlogPost` → `blog_post`.
pub fn snake_case(name: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = name.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_ascii_uppercase() {
            let prev_lower = i > 0 && (chars[i - 1].is_ascii_lowercase() || chars[i - 1].is_ascii_digit());
            let next_lower = chars.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
            if i > 0 && (prev_lower || (next_lower && chars[i - 1].is_ascii_uppercase())) {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// English plural of a snake_case word, the common cases Laravel's tables use.
pub fn plural(word: &str) -> String {
    let vowel_before_y = word.len() >= 2 && "aeiou".contains(&word[word.len() - 2..word.len() - 1]);
    if word.ends_with('y') && !vowel_before_y {
        format!("{}ies", &word[..word.len() - 1])
    } else if ["s", "x", "z", "ch", "sh"].iter().any(|end| word.ends_with(end)) {
        format!("{word}es")
    } else {
        format!("{word}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
