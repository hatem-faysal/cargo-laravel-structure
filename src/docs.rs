//! Updates `src/...` paths and renamed modules in Markdown files such as
//! `AGENTS.md`, so the docs and AI agents describe the new structure.

use crate::paths::{map_src_dir, map_src_file};
use crate::rules::MODULE_RENAMES;

pub fn update(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(found) = rest.find("src/") {
        let before = &rest[..found];
        out.push_str(before);
        let previous = out.chars().last();
        let path_start = found + "src/".len();
        let len = rest[path_start..]
            .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '/' | '-')))
            .unwrap_or(rest.len() - path_start);
        let mut path = &rest[path_start..path_start + len];
        while path.ends_with('.') {
            path = &path[..path.len() - 1];
        }

        // Only whole paths: skip `resources/js/src/` and a bare `src/`.
        let standalone = previous.is_none_or(|c| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '/' | '-')));
        if standalone && !path.is_empty() {
            let mapped = if path.ends_with(".rs") {
                map_src_file(path, |_| false)
            } else {
                let dir = map_src_dir(path);
                if path.ends_with('/') { format!("{dir}/") } else { dir }
            };
            out.push_str(&mapped);
            rest = &rest[path_start + path.len()..];
        } else {
            out.push_str("src/");
            rest = &rest[path_start..];
        }
    }
    out.push_str(rest);

    for rename in MODULE_RENAMES {
        let parent = rename.parent.join("::");
        out = out.replace(
            &format!("{parent}::{}", rename.from),
            &format!("{parent}::{}", rename.to),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_paths_and_modules() {
        let text = "- `src/http/handlers/` — handlers.\n- See src/models/post.rs.\n- `src/app.rs`\n- use crate::http::handlers::posts;";
        let expected = "- `app/Http/Controllers/` — handlers.\n- See app/Models/Post.rs.\n- `bootstrap/app.rs`\n- use crate::http::controllers::posts;";
        assert_eq!(update(text), expected);
    }

    #[test]
    fn leaves_other_paths_alone() {
        let text = "resources/js/src/app.ts and a bare src/ folder";
        assert_eq!(update(text), text);
    }
}
