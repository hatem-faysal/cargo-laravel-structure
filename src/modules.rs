//! Finds the `mod name;` declarations in a file and the file each one loads.

use anyhow::{Context, Result, bail};
use proc_macro2::{LineColumn, Span};
use syn::{Expr, ExprLit, Item, ItemMod, Lit, Meta, Visibility};

use crate::paths::{file_name, join, normalize, parent};

/// A `mod name;` declaration whose body lives in another file.
#[derive(Debug, Clone)]
pub struct ModDecl {
    pub ident: String,
    /// The value of `#[path = "..."]`, with the span of its string literal.
    pub path_attr: Option<(String, LineColumn, LineColumn)>,
    /// Where `pub mod ...` starts, after any attributes.
    pub start: LineColumn,
    /// The span of the module's name.
    pub ident_span: (LineColumn, LineColumn),
}

pub fn parse_decls(file: &str, source: &str) -> Result<Vec<ModDecl>> {
    let syntax = syn::parse_file(source).with_context(|| format!("could not parse {file}"))?;
    let mut decls = Vec::new();
    for item in &syntax.items {
        if let Item::Mod(item) = item {
            collect(file, item, &mut decls, false)?;
        }
    }
    Ok(decls)
}

fn collect(file: &str, item: &ItemMod, decls: &mut Vec<ModDecl>, inline: bool) -> Result<()> {
    if let Some((_, items)) = &item.content {
        for inner in items {
            if let Item::Mod(inner) = inner {
                collect(file, inner, decls, true)?;
            }
        }
        return Ok(());
    }
    if inline {
        bail!(
            "{file}: `mod {};` inside an inline module is not supported yet; move it to its own file first",
            item.ident
        );
    }
    for attr in &item.attrs {
        let path_in_cfg_attr = match &attr.meta {
            Meta::List(list) if attr.path().is_ident("cfg_attr") => {
                list.tokens.clone().into_iter().any(|token| token.to_string() == "path")
            }
            _ => false,
        };
        if path_in_cfg_attr {
            bail!(
                "{file}: `#[cfg_attr(..., path = ...)]` on `mod {}` is not supported",
                item.ident
            );
        }
    }

    let path_attr = item.attrs.iter().find_map(|attr| {
        if !attr.path().is_ident("path") {
            return None;
        }
        match &attr.meta {
            Meta::NameValue(nv) => match &nv.value {
                Expr::Lit(ExprLit {
                    lit: Lit::Str(value), ..
                }) => Some((value.value(), value.span().start(), value.span().end())),
                _ => None,
            },
            _ => None,
        }
    });

    let start = match &item.vis {
        Visibility::Public(token) => token.span.start(),
        Visibility::Restricted(restricted) => restricted.pub_token.span.start(),
        Visibility::Inherited => item.mod_token.span.start(),
    };

    let ident = item.ident.to_string();
    let ident = ident.strip_prefix("r#").unwrap_or(&ident).to_owned();
    let span: Span = item.ident.span();

    decls.push(ModDecl {
        ident,
        path_attr,
        start,
        ident_span: (span.start(), span.end()),
    });
    Ok(())
}

/// Whether a file resolves child modules from its own folder, like `mod.rs`
/// and crate roots do. Other files resolve them from a folder named after them.
pub fn is_mod_rs(file: &str, crate_roots: &[&str]) -> bool {
    file_name(file) == "mod.rs" || crate_roots.contains(&file)
}

/// The folder a file looks in for `mod name;` without `#[path]`.
pub fn child_dir(file: &str, crate_roots: &[&str]) -> String {
    if is_mod_rs(file, crate_roots) {
        parent(file).to_owned()
    } else {
        let stem = file_name(file).trim_end_matches(".rs");
        join(parent(file), stem)
    }
}

/// The two files Rust tries for `mod name;` without `#[path]`.
pub fn default_targets(file: &str, ident: &str, crate_roots: &[&str]) -> [String; 2] {
    let dir = child_dir(file, crate_roots);
    [
        join(&dir, &format!("{ident}.rs")),
        join(&dir, &format!("{ident}/mod.rs")),
    ]
}

/// The file a declaration loads, using `exists` to pick between the defaults.
pub fn resolve(file: &str, decl: &ModDecl, crate_roots: &[&str], exists: impl Fn(&str) -> bool) -> Option<String> {
    match &decl.path_attr {
        // `#[path]` outside an inline module is relative to the declaring file's folder.
        Some((value, _, _)) => normalize(&join(parent(file), value)),
        None => default_targets(file, &decl.ident, crate_roots)
            .into_iter()
            .find(|candidate| exists(candidate)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_file_modules_and_path_attributes() {
        let source = "mod app;\n#[path = \"../database/seeders/mod.rs\"]\npub mod seeders;\npub(crate) mod http;\n#[cfg(test)]\nmod tests {}\n";
        let decls = parse_decls("src/lib.rs", source).unwrap();
        let idents: Vec<_> = decls.iter().map(|d| d.ident.as_str()).collect();
        assert_eq!(idents, ["app", "seeders", "http"]);
        assert_eq!(decls[1].path_attr.as_ref().unwrap().0, "../database/seeders/mod.rs");
        assert_eq!(decls[2].start, LineColumn { line: 4, column: 0 });
    }

    #[test]
    fn rejects_file_modules_inside_inline_modules() {
        assert!(parse_decls("src/lib.rs", "mod outer { mod inner; }").is_err());
    }

    #[test]
    fn resolves_like_rustc() {
        let roots = ["src/lib.rs"];
        assert_eq!(child_dir("src/lib.rs", &roots), "src");
        assert_eq!(child_dir("src/http/mod.rs", &roots), "src/http");
        assert_eq!(child_dir("src/services.rs", &roots), "src/services");
        let decl = parse_decls("src/lib.rs", "#[path = \"../database/seeders/mod.rs\"] mod seeders;").unwrap();
        assert_eq!(
            resolve("src/lib.rs", &decl[0], &roots, |_| true).as_deref(),
            Some("database/seeders/mod.rs")
        );
    }
}
