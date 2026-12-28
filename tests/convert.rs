//! Runs the tool on a small project shaped like a Laravel for Rust application
//! (tests/fixtures/app) and builds the result.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use cargo_laravel_structure::{Options, Report, diffs, run};

fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/app"),
        dir.path(),
    );
    fs::rename(dir.path().join("Cargo.toml.fixture"), dir.path().join("Cargo.toml")).unwrap();
    let stub = dir.path().join("stub/laravel-rust");
    fs::rename(stub.join("Cargo.toml.fixture"), stub.join("Cargo.toml")).unwrap();
    dir
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn options(root: &Path) -> Options {
    Options {
        root: root.to_path_buf(),
        dry_run: false,
        check: true,
    }
}

fn read(root: &Path, file: &str) -> String {
    fs::read_to_string(root.join(file)).unwrap_or_else(|_| panic!("{file} is missing"))
}

fn cargo(root: &Path, args: &[&str]) -> std::process::Output {
    Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(args)
        .current_dir(root)
        .output()
        .unwrap()
}

fn files(root: &Path, dir: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack: Vec<PathBuf> = vec![root.join(dir)];
    while let Some(current) = stack.pop() {
        for entry in fs::read_dir(current).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"));
            }
        }
    }
    out.sort();
    out
}

#[test]
fn moves_the_project_into_the_laravel_structure_and_it_still_builds() {
    let project = fixture();
    let root = project.path();

    let report = run(&options(root)).unwrap();
    assert!(matches!(report, Report::Done(_)));

    assert!(!root.join("src").exists(), "src/ should be gone");
    assert_eq!(
        files(root, "bootstrap"),
        [
            "bootstrap/app.rs",
            "bootstrap/lib.rs",
            "bootstrap/main.rs",
            "bootstrap/testing.rs"
        ]
    );
    assert_eq!(
        files(root, "app"),
        [
            "app/Http/Controllers/Api/Posts.rs",
            "app/Http/Controllers/Api/mod.rs",
            "app/Http/Controllers/Welcome.rs",
            "app/Http/Controllers/mod.rs",
            "app/Http/Middleware/mod.rs",
            "app/Http/mod.rs",
            "app/Models/User.rs",
            "app/Models/mod.rs",
            "app/Services/PaymentService.rs",
            "app/Services/mod.rs",
            "app/Services/posts.txt",
        ]
    );
    assert_eq!(files(root, "routes"), ["routes/mod.rs", "routes/web.rs"]);
    assert_eq!(files(root, "config"), ["config/database.rs", "config/mod.rs"]);

    let lib = read(root, "bootstrap/lib.rs");
    assert!(lib.contains("#[path = \"../app/Http/mod.rs\"]\npub mod http;"), "{lib}");
    assert!(
        lib.contains("#[path = \"../database/seeders/mod.rs\"]\npub mod seeders;"),
        "{lib}"
    );
    assert!(lib.contains("mod app;\n"), "{lib}");
    assert!(read(root, "app/Http/mod.rs").contains("#[path = \"Controllers/mod.rs\"]\npub mod controllers;"));
    assert!(read(root, "routes/web.rs").contains("use crate::http::{controllers, middleware};"));
    assert!(read(root, "routes/web.rs").contains("controllers::welcome::show()"));
    assert!(read(root, "app/Http/Middleware/mod.rs").contains("super::controllers::welcome"));
    assert!(read(root, "database/seeders/mod.rs").contains("crate::http::controllers::api::posts"));
    assert!(read(root, "tests/smoke.rs").contains("use app::http::controllers::welcome;"));
    assert!(read(root, "app/Http/Controllers/Api/Posts.rs").contains("include_str!(\"../../../Services/posts.txt\")"));

    let manifest = read(root, "Cargo.toml");
    assert!(
        manifest.contains("[lib]\nname = \"app\"\npath = \"bootstrap/lib.rs\""),
        "{manifest}"
    );
    assert!(
        manifest.contains("[[bin]]\nname = \"fixture-app\"\npath = \"bootstrap/main.rs\""),
        "{manifest}"
    );
    assert!(
        read(root, "AGENTS.md")
            .contains("`app/Http/Controllers/` — Request handlers, used as `crate::http::controllers::welcome`")
    );
    assert!(read(root, "AGENTS.md").contains("`app/Models/User.rs`"));
    assert!(
        read(root, "package.json")
            .contains("--watch app --watch bootstrap --watch config --watch routes --watch database/migrations")
    );

    let tests = cargo(root, &["test", "--quiet"]);
    assert!(tests.status.success(), "{}", String::from_utf8_lossy(&tests.stderr));
    let output = cargo(root, &["run", "--quiet"]);
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "welcome 3 posts");

    // Running it again changes nothing.
    assert!(matches!(run(&options(root)).unwrap(), Report::AlreadyStructured(_)));
}

#[test]
fn dry_run_changes_nothing() {
    let project = fixture();
    let root = project.path();
    let before = files(root, "");

    let report = run(&Options {
        dry_run: true,
        ..options(root)
    })
    .unwrap();
    let Report::DryRun(plan) = report else {
        panic!("expected a dry run")
    };
    assert!(plan.moves.contains(&(
        "src/http/handlers/welcome.rs".into(),
        "app/Http/Controllers/Welcome.rs".into()
    )));
    assert_eq!(files(root, ""), before);
}

#[test]
fn restores_the_project_when_the_build_fails() {
    let project = fixture();
    let root = project.path();
    // A raw string path is left alone, so it breaks once the file moves.
    fs::write(
        root.join("src/models/user.rs"),
        "pub struct User;\npub const DATA: &str = include_str!(r\"../services/posts.txt\");\n",
    )
    .unwrap();
    let before: Vec<(String, String)> = files(root, "")
        .into_iter()
        .map(|f| (f.clone(), read(root, &f)))
        .collect();

    let error = run(&options(root)).err().expect("the build should fail");
    assert!(format!("{error:#}").contains("restored"), "{error:#}");

    let after: Vec<(String, String)> = files(root, "")
        .into_iter()
        .filter(|f| !f.starts_with("target/") && f != "Cargo.lock")
        .map(|f| (f.clone(), read(root, &f)))
        .collect();
    assert_eq!(after, before);
    assert!(!root.join("app").exists() && !root.join("bootstrap").exists());
}

#[test]
fn sets_up_the_database_from_env() {
    let project = fixture();
    let root = project.path();
    let manifest = read(root, "Cargo.toml").replace(
        "laravel-rust = { path = \"stub/laravel-rust\" }",
        "laravel-rust = { path = \"stub/laravel-rust\", features = [\"database-postgres\", \"redis\"] }",
    );
    fs::write(root.join("Cargo.toml"), manifest).unwrap();
    fs::write(
        root.join(".env"),
        "DB_CONNECTION=mysql
DB_HOST=127.0.0.1
DB_DATABASE=shop
DB_USERNAME=admin
DB_PASSWORD=p@ss
",
    )
    .unwrap();

    // No git repository and no commit: the tool runs anyway.
    let report = run(&Options {
        check: false,
        ..options(root)
    })
    .unwrap();
    assert!(matches!(report, Report::Done(_)));
    assert!(read(root, ".env").contains("DATABASE_URL=\"mysql://admin:p%40ss@127.0.0.1:3306/shop\""));
    let manifest = read(root, "Cargo.toml");
    assert!(
        manifest.contains("features = [\"database-mysql\", \"redis\"]"),
        "{manifest}"
    );
    assert!(manifest.contains("path = \"bootstrap/lib.rs\""));

    // Changing the database later only touches the database settings.
    fs::write(
        root.join(".env"),
        read(root, ".env").replace("DB_CONNECTION=mysql", "DB_CONNECTION=pgsql"),
    )
    .unwrap();
    let Report::Done(plan) = run(&Options {
        check: false,
        ..options(root)
    })
    .unwrap() else {
        panic!("expected the database to change");
    };
    assert!(plan.moves.is_empty());
    assert!(read(root, ".env").contains("DATABASE_URL=\"postgres://admin:p%40ss@127.0.0.1:5432/shop\""));
    assert!(read(root, "Cargo.toml").contains("\"database-postgres\""));
    assert!(matches!(run(&options(root)).unwrap(), Report::AlreadyStructured(_)));
}

#[test]
fn refuses_a_project_without_laravel() {
    let project = fixture();
    let root = project.path();
    let manifest = read(root, "Cargo.toml").replace("laravel-rust = { path = \"stub/laravel-rust\" }\n", "");
    fs::write(root.join("Cargo.toml"), manifest).unwrap();

    let error = run(&options(root))
        .err()
        .expect("a project without laravel-rust is refused");
    assert!(format!("{error}").contains("laravel-rust"), "{error}");
    assert!(root.join("src/lib.rs").exists() && !root.join("app").exists());
}

#[test]
fn dry_run_prints_diffs_and_changes_nothing() {
    let project = fixture();
    let root = project.path();
    let Report::DryRun(plan) = run(&Options {
        dry_run: true,
        ..options(root)
    })
    .unwrap() else {
        panic!("expected a dry run");
    };
    let changes = diffs(root, &plan);
    let lib = changes
        .iter()
        .find(|(file, _)| file == "bootstrap/lib.rs")
        .map(|(_, diff)| diff.as_str())
        .expect("bootstrap/lib.rs changes");
    assert!(lib.starts_with("--- src/lib.rs → bootstrap/lib.rs\n"), "{lib}");
    assert!(lib.contains("+#[path = "), "{lib}");
    assert!(root.join("src/lib.rs").exists() && !root.join("app").exists());
}
