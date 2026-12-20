//! Renames module paths in code, like `crate::http::handlers` → `crate::http::controllers`.
//!
//! Works on tokens, so strings and comments are never changed, and paths inside
//! macro calls such as `route.get("/", handlers::welcome::show)` are.

use std::str::FromStr;

use anyhow::{Result, anyhow};
use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};

use crate::edits::{Edit, LineIndex};
use crate::rules::ModuleRename;

/// Edits for one file. `module` is the file's module path from the crate root,
/// when known; it lets `self::`, `super::` and bare paths be resolved.
pub fn rename_edits(source: &str, module: Option<&[String]>, renames: &[ModuleRename]) -> Result<Vec<Edit>> {
    let stream = TokenStream::from_str(source).map_err(|error| anyhow!("{error}"))?;
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    let index = LineIndex::new(source);
    let scan = Scan {
        module,
        renames,
        index: &index,
    };
    let mut found = Found::default();
    scan.walk(&tokens, None, &mut found);

    // `use crate::http::{handlers, ...};` brings in the name `handlers`, so its
    // uses in this file, like `handlers::users::index`, follow the new name.
    for rename in found.imported {
        scan.walk_imported(&tokens, rename, &mut found.edits);
    }
    found.edits.sort_by_key(|edit| edit.start);
    found.edits.dedup_by_key(|edit| edit.start);
    Ok(found.edits)
}

#[derive(Default)]
struct Found<'a> {
    edits: Vec<Edit>,
    /// Renames whose module was imported by name in this file.
    imported: Vec<&'a ModuleRename>,
}

struct Scan<'a> {
    module: Option<&'a [String]>,
    renames: &'a [ModuleRename],
    index: &'a LineIndex<'a>,
}

impl<'a> Scan<'a> {
    /// `context` is the path before a `{ ... }` use group, like `crate::http` in
    /// `use crate::http::{handlers, middleware};`.
    fn walk(&self, tokens: &[TokenTree], context: Option<&[String]>, found: &mut Found<'a>) {
        for (i, token) in tokens.iter().enumerate() {
            match token {
                TokenTree::Group(group) => {
                    let inner: Vec<TokenTree> = group.stream().into_iter().collect();
                    // `crate::http::{ ... }`: the group continues the path before it.
                    let group_context = (group.delimiter() == Delimiter::Brace && i >= 2 && is_path_sep(tokens, i - 2))
                        .then(|| self.path_before(tokens, i, context));
                    self.walk(&inner, group_context.as_deref(), found);
                }
                TokenTree::Ident(ident) => {
                    let name = ident.to_string();
                    for rename in self.renames.iter().filter(|rename| rename.from == name) {
                        if self.should_rename(tokens, i, context, rename) {
                            found.edits.push(self.edit(ident, rename));
                            let is_leaf = !is_path_sep(tokens, i + 1)
                                && !matches!(tokens.get(i + 1), Some(TokenTree::Ident(next)) if next == "as")
                                && !matches!(i.checked_sub(1).map(|j| &tokens[j]), Some(TokenTree::Ident(prev)) if prev == "mod");
                            if is_leaf && !found.imported.iter().any(|r| std::ptr::eq(*r, rename)) {
                                found.imported.push(rename);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Renames every bare `handlers::...` path in the file.
    fn walk_imported(&self, tokens: &[TokenTree], rename: &ModuleRename, edits: &mut Vec<Edit>) {
        for (i, token) in tokens.iter().enumerate() {
            match token {
                TokenTree::Group(group) => {
                    let inner: Vec<TokenTree> = group.stream().into_iter().collect();
                    self.walk_imported(&inner, rename, edits);
                }
                TokenTree::Ident(ident) if *ident == rename.from => {
                    let bare = !(i >= 2 && is_path_sep(tokens, i - 2));
                    if bare && is_path_sep(tokens, i + 1) {
                        edits.push(self.edit(ident, rename));
                    }
                }
                _ => {}
            }
        }
    }

    fn edit(&self, ident: &proc_macro2::Ident, rename: &ModuleRename) -> Edit {
        let span = ident.span();
        Edit {
            start: self.index.offset(span.start()),
            end: self.index.offset(span.end()),
            text: rename.to.to_owned(),
        }
    }

    fn should_rename(&self, tokens: &[TokenTree], i: usize, context: Option<&[String]>, rename: &ModuleRename) -> bool {
        let prefix = self.path_before(tokens, i, context);
        let parent: Vec<String> = rename.parent.iter().map(|s| (*s).to_owned()).collect();

        if !prefix.is_empty() {
            // `crate::http::handlers`, `app::http::handlers`, `super::http::handlers`.
            if prefix.ends_with(&parent) {
                return true;
            }
            // `self::handlers` or `super::handlers` from inside the parent module.
            if matches!(prefix[0].as_str(), "self" | "super") {
                return self.resolve(&prefix).is_some_and(|path| path == parent);
            }
            return false;
        }

        // A bare `handlers` inside the parent module: `mod handlers;` or `handlers::welcome`.
        let after_mod = i >= 1 && matches!(&tokens[i - 1], TokenTree::Ident(prev) if prev == "mod");
        let before_sep = is_path_sep(tokens, i + 1);
        (after_mod || before_sep) && self.module.is_some_and(|module| module == parent.as_slice())
    }

    /// The path segments right before `tokens[end]`, joined with the use group
    /// context when the path starts the group or follows a comma in it.
    fn path_before(&self, tokens: &[TokenTree], end: usize, context: Option<&[String]>) -> Vec<String> {
        let mut segments = Vec::new();
        let mut start = end;
        while start >= 3 && is_path_sep(tokens, start - 2) {
            match &tokens[start - 3] {
                TokenTree::Ident(ident) => {
                    segments.push(ident.to_string());
                    start -= 3;
                }
                _ => break,
            }
        }
        segments.reverse();

        let starts_group_item = start == 0 || matches!(&tokens[start - 1], TokenTree::Punct(p) if p.as_char() == ',');
        if let Some(context) = context.filter(|_| starts_group_item) {
            let mut full = context.to_vec();
            full.extend(segments);
            return full;
        }
        segments
    }

    fn resolve(&self, prefix: &[String]) -> Option<Vec<String>> {
        let mut path = self.module?.to_vec();
        let mut rest = prefix;
        if rest.first().is_some_and(|s| s == "self") {
            rest = &rest[1..];
        }
        while rest.first().is_some_and(|s| s == "super") {
            path.pop()?;
            rest = &rest[1..];
        }
        path.extend(rest.iter().cloned());
        Some(path)
    }
}

/// Whether `tokens[i]` and `tokens[i + 1]` form `::`.
fn is_path_sep(tokens: &[TokenTree], i: usize) -> bool {
    matches!(
        (tokens.get(i), tokens.get(i + 1)),
        (Some(TokenTree::Punct(a)), Some(TokenTree::Punct(b)))
            if a.as_char() == ':' && a.spacing() == Spacing::Joint && b.as_char() == ':'
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edits::apply;
    use crate::rules::MODULE_RENAMES;

    fn rename(source: &str, module: Option<&[&str]>) -> String {
        let module: Option<Vec<String>> = module.map(|m| m.iter().map(|s| (*s).to_owned()).collect());
        let edits = rename_edits(source, module.as_deref(), MODULE_RENAMES).unwrap();
        apply(source, edits)
    }

    #[test]
    fn renames_absolute_paths() {
        assert_eq!(
            rename("use crate::http::handlers::welcome;", None),
            "use crate::http::controllers::welcome;"
        );
        assert_eq!(
            rename("use app::http::handlers::User;", None),
            "use app::http::controllers::User;"
        );
    }

    #[test]
    fn renames_inside_use_groups() {
        assert_eq!(
            rename("use crate::http::{handlers, middleware};", None),
            "use crate::http::{controllers, middleware};"
        );
        assert_eq!(
            rename("use crate::{http::{middleware, handlers::{a, b}}, models};", None),
            "use crate::{http::{middleware, controllers::{a, b}}, models};"
        );
    }

    #[test]
    fn renames_inside_macros_and_functions() {
        assert_eq!(
            rename(
                "fn routes(r: &mut R) { r.get(\"/\", crate::http::handlers::welcome::show); }",
                None
            ),
            "fn routes(r: &mut R) { r.get(\"/\", crate::http::controllers::welcome::show); }"
        );
    }

    #[test]
    fn renames_relative_paths_in_the_parent_module() {
        assert_eq!(
            rename("pub mod handlers;\npub mod middleware;", Some(&["http"])),
            "pub mod controllers;\npub mod middleware;"
        );
        assert_eq!(
            rename("pub use handlers::welcome;", Some(&["http"])),
            "pub use controllers::welcome;"
        );
        assert_eq!(
            rename("use super::handlers::x;", Some(&["http", "middleware"])),
            "use super::controllers::x;"
        );
        assert_eq!(
            rename("use self::handlers::x;", Some(&["http"])),
            "use self::controllers::x;"
        );
    }

    #[test]
    fn renames_uses_of_an_imported_module() {
        let source = "use crate::http::{handlers, middleware};\nfn r() { get(handlers::users::index); }";
        let expected = "use crate::http::{controllers, middleware};\nfn r() { get(controllers::users::index); }";
        assert_eq!(rename(source, None), expected);
        // An alias keeps its own name.
        let aliased = "use crate::http::handlers as h;\nfn r() { get(h::users::index); }";
        assert_eq!(
            rename(aliased, None),
            "use crate::http::controllers as h;\nfn r() { get(h::users::index); }"
        );
    }

    #[test]
    fn leaves_everything_else_alone() {
        let untouched = [
            ("let handlers = 1; // handlers", Some(&["http"][..])),
            ("const S: &str = \"crate::http::handlers\";", None),
            ("mod handlers;", Some(&["other"][..])),
            ("use super::handlers::x;", Some(&["models", "user"][..])),
            ("use crate::events::handlers;", None),
        ];
        for (source, module) in untouched {
            assert_eq!(rename(source, module), source);
        }
    }
}
