//! `include_str!`, `include_bytes!` and `include!` take paths relative to the
//! file they are in. When either side moves, the path is written again.

use std::str::FromStr;

use anyhow::{Result, anyhow};
use proc_macro2::{TokenStream, TokenTree};

use crate::edits::{Edit, LineIndex};
use crate::paths::{join, normalize, parent, relative};

const MACROS: &[&str] = &["include_str", "include_bytes", "include"];

/// Edits for a file that moves from `old_file` to `new_file`; `moved` gives the
/// new location of any file in the project.
pub fn include_edits(
    source: &str,
    old_file: &str,
    new_file: &str,
    moved: &impl Fn(&str) -> String,
) -> Result<Vec<Edit>> {
    let stream = TokenStream::from_str(source).map_err(|error| anyhow!("{error}"))?;
    let index = LineIndex::new(source);
    let mut edits = Vec::new();
    walk(
        &stream.into_iter().collect::<Vec<_>>(),
        &mut |literal: &proc_macro2::Literal| {
            let text = literal.to_string();
            // Only plain string literals; `concat!(env!("CARGO_MANIFEST_DIR"), ...)` is not relative.
            let Some(value) = text.strip_prefix('"').and_then(|t| t.strip_suffix('"')) else {
                return;
            };
            if value.contains('\\') || value.starts_with('/') {
                return;
            }
            let Some(target) = normalize(&join(parent(old_file), value)) else {
                return;
            };
            let wanted = relative(parent(new_file), &moved(&target));
            if wanted != value {
                let span = literal.span();
                edits.push(Edit {
                    start: index.offset(span.start()),
                    end: index.offset(span.end()),
                    text: format!("\"{wanted}\""),
                });
            }
        },
    );
    Ok(edits)
}

fn walk(tokens: &[TokenTree], on_path: &mut impl FnMut(&proc_macro2::Literal)) {
    for (i, token) in tokens.iter().enumerate() {
        if let TokenTree::Group(group) = token {
            let inner: Vec<TokenTree> = group.stream().into_iter().collect();
            let is_include = i >= 2
                && matches!(&tokens[i - 2], TokenTree::Ident(name) if MACROS.iter().any(|m| name == m))
                && matches!(&tokens[i - 1], TokenTree::Punct(p) if p.as_char() == '!');
            if let (true, [TokenTree::Literal(literal)]) = (is_include, inner.as_slice()) {
                on_path(literal);
            } else {
                walk(&inner, on_path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edits::apply;

    fn moved(path: &str) -> String {
        match path {
            "src/support/stub.txt" => "app/Support/stub.txt".into(),
            other => other.into(),
        }
    }

    #[test]
    fn rewrites_paths_when_files_move() {
        let source = "const A: &str = include_str!(\"../../support/stub.txt\");\nconst B: &[u8] = include_bytes!(\"../../../resources/logo.png\");";
        let edits = include_edits(
            source,
            "src/http/handlers/posts.rs",
            "app/Http/Controllers/Posts.rs",
            &moved,
        )
        .unwrap();
        assert_eq!(
            apply(source, edits),
            "const A: &str = include_str!(\"../../Support/stub.txt\");\nconst B: &[u8] = include_bytes!(\"../../../resources/logo.png\");"
        );
    }

    #[test]
    fn leaves_manifest_relative_paths_alone() {
        let source = "const A: &str = include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/x.txt\"));";
        let edits = include_edits(source, "src/a.rs", "app/A.rs", &moved).unwrap();
        assert!(edits.is_empty());
    }
}
