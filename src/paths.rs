//! Path helpers. Every path in this crate is relative to the project root and uses `/`.

use crate::rules::{BOOTSTRAP_DIR, BOOTSTRAP_FILES, Case, DIR_RULES};

/// `user_controller` → `UserController`, `api` → `Api`.
pub fn pascal_case(name: &str) -> String {
    name.split(['_', '-'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect::<String>(),
                None => String::new(),
            }
        })
        .collect()
}

pub fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

pub fn file_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

pub fn join(dir: &str, path: &str) -> String {
    if dir.is_empty() {
        path.to_owned()
    } else {
        format!("{dir}/{path}")
    }
}

/// Resolves `.` and `..` segments. Returns `None` when the path leaves the root.
pub fn normalize(path: &str) -> Option<String> {
    let mut out: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                out.pop()?;
            }
            other => out.push(other),
        }
    }
    Some(out.join("/"))
}

/// The path to `to` as written from inside the folder `from_dir`.
pub fn relative(from_dir: &str, to: &str) -> String {
    let from: Vec<&str> = from_dir.split('/').filter(|s| !s.is_empty()).collect();
    let to: Vec<&str> = to.split('/').filter(|s| !s.is_empty()).collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts = vec![".."; from.len() - common];
    parts.extend(&to[common..]);
    parts.join("/")
}

/// Where a file below `src/` goes. `rel` is relative to `src/`, and `is_dir`
/// says whether a path relative to `src/` is a folder.
///
/// A module file that has a folder of the same name (`services.rs` next to
/// `services/`) becomes that folder's `mod.rs`, as Laravel has no such files.
pub fn map_src_file(rel: &str, is_dir: impl Fn(&str) -> bool) -> String {
    if BOOTSTRAP_FILES.contains(&rel) {
        return join(BOOTSTRAP_DIR, rel);
    }

    let mut segments: Vec<String> = rel.split('/').map(str::to_owned).collect();
    let name = segments.pop().unwrap_or_default();

    let module_name = name.strip_suffix(".rs").filter(|stem| *stem != "mod");
    let file = match module_name {
        Some(stem) => {
            let module_path = join(&segments.join("/"), stem);
            if is_dir(&module_path) || is_rule_dir(&module_path) {
                segments.push(stem.to_owned());
                "mod.rs".to_owned()
            } else {
                name
            }
        }
        None => name,
    };

    let (to, case, rest) = apply_rule(&segments);
    let mut out: Vec<String> = vec![to.to_owned()];
    out.extend(rest.iter().map(|segment| rename_dir(segment, case)));
    out.push(rename_file(&file, case));
    out.retain(|segment| !segment.is_empty());
    out.join("/")
}

/// Where a folder below `src/` goes. `rel` is relative to `src/`.
pub fn map_src_dir(rel: &str) -> String {
    let segments: Vec<String> = rel.split('/').filter(|s| !s.is_empty()).map(str::to_owned).collect();
    let (to, case, rest) = apply_rule(&segments);
    let mut out: Vec<String> = vec![to.to_owned()];
    out.extend(rest.iter().map(|segment| rename_dir(segment, case)));
    out.retain(|segment| !segment.is_empty());
    out.join("/")
}

fn is_rule_dir(path: &str) -> bool {
    DIR_RULES.iter().any(|rule| !rule.from.is_empty() && rule.from == path)
}

fn apply_rule(dirs: &[String]) -> (&'static str, Case, &[String]) {
    let rule = DIR_RULES
        .iter()
        .filter(|rule| {
            let from: Vec<&str> = rule.from.split('/').filter(|s| !s.is_empty()).collect();
            from.len() <= dirs.len() && from.iter().zip(dirs).all(|(a, b)| a == b)
        })
        .max_by_key(|rule| rule.from.len())
        .expect("DIR_RULES must end with a fallback rule");
    let matched = rule.from.split('/').filter(|s| !s.is_empty()).count();
    (rule.to, rule.case, &dirs[matched..])
}

fn rename_dir(name: &str, case: Case) -> String {
    match case {
        Case::Pascal => pascal_case(name),
        Case::Keep => name.to_owned(),
    }
}

fn rename_file(name: &str, case: Case) -> String {
    match (case, name.strip_suffix(".rs")) {
        (Case::Pascal, Some(stem)) if stem != "mod" => format!("{}.rs", pascal_case(stem)),
        _ => name.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_dirs(_: &str) -> bool {
        false
    }

    #[test]
    fn pascal_case_follows_laravel() {
        assert_eq!(pascal_case("user_controller"), "UserController");
        assert_eq!(pascal_case("handle_inertia_requests"), "HandleInertiaRequests");
        assert_eq!(pascal_case("api"), "Api");
        assert_eq!(pascal_case("v1"), "V1");
    }

    #[test]
    fn maps_template_files() {
        let cases = [
            ("lib.rs", "bootstrap/lib.rs"),
            ("main.rs", "bootstrap/main.rs"),
            ("app.rs", "bootstrap/app.rs"),
            ("testing.rs", "bootstrap/testing.rs"),
            ("http/mod.rs", "app/Http/mod.rs"),
            ("http/handlers/mod.rs", "app/Http/Controllers/mod.rs"),
            ("http/handlers/welcome.rs", "app/Http/Controllers/Welcome.rs"),
            ("http/handlers/api/posts.rs", "app/Http/Controllers/Api/Posts.rs"),
            (
                "http/middleware/handle_inertia_requests.rs",
                "app/Http/Middleware/HandleInertiaRequests.rs",
            ),
            ("models/user.rs", "app/Models/User.rs"),
            ("console/inspire.rs", "app/Console/Inspire.rs"),
            ("events/mod.rs", "app/Events/mod.rs"),
            ("routes/web.rs", "routes/web.rs"),
            ("config/database.rs", "config/database.rs"),
            ("support/billing/invoice.rs", "app/Support/Billing/Invoice.rs"),
            ("services/payment_service.rs", "app/Services/PaymentService.rs"),
            ("features.rs", "app/Features.rs"),
        ];
        for (from, to) in cases {
            assert_eq!(map_src_file(from, no_dirs), to, "{from}");
        }
    }

    #[test]
    fn module_files_with_a_folder_become_mod_rs() {
        let dirs = |path: &str| path == "services";
        assert_eq!(map_src_file("services.rs", dirs), "app/Services/mod.rs");
        assert_eq!(map_src_file("routes.rs", no_dirs), "routes/mod.rs");
        assert_eq!(map_src_file("http/handlers.rs", no_dirs), "app/Http/Controllers/mod.rs");
    }

    #[test]
    fn maps_folders() {
        assert_eq!(map_src_dir("http/handlers/"), "app/Http/Controllers");
        assert_eq!(map_src_dir("notifications"), "app/Notifications");
        assert_eq!(map_src_dir("routes"), "routes");
    }

    #[test]
    fn relative_paths() {
        assert_eq!(relative("bootstrap", "app/Http/mod.rs"), "../app/Http/mod.rs");
        assert_eq!(
            relative("app/Http", "app/Http/Controllers/mod.rs"),
            "Controllers/mod.rs"
        );
        assert_eq!(relative("bootstrap", "bootstrap/app.rs"), "app.rs");
        assert_eq!(
            normalize("src/../database/seeders/mod.rs").as_deref(),
            Some("database/seeders/mod.rs")
        );
        assert_eq!(normalize("../x"), None);
    }
}
