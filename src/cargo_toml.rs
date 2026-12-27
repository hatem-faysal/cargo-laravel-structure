//! Points `Cargo.toml` at `bootstrap/lib.rs` and `bootstrap/main.rs`.

use anyhow::{Context, Result, bail};
use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, value};

pub const LIB_PATH: &str = "bootstrap/lib.rs";
pub const MAIN_PATH: &str = "bootstrap/main.rs";

/// The manifest's state before the tool runs.
pub enum Layout {
    /// `[lib]` uses the default `src/lib.rs`.
    Template,
    /// `[lib] path` already points at `bootstrap/lib.rs`.
    Structured,
}

/// Whether `[dependencies]` has `laravel-rust`, by that name or renamed with `package`.
pub fn depends_on_laravel(manifest: &str) -> Result<bool> {
    let doc: DocumentMut = manifest.parse().context("could not parse Cargo.toml")?;
    let Some(deps) = doc.get("dependencies").and_then(Item::as_table_like) else {
        return Ok(false);
    };
    Ok(deps
        .iter()
        .any(|(key, item)| key == "laravel-rust" || item.get("package").and_then(Item::as_str) == Some("laravel-rust")))
}

pub fn layout(manifest: &str) -> Result<Layout> {
    let doc: DocumentMut = manifest.parse().context("could not parse Cargo.toml")?;
    match doc.get("lib").and_then(|lib| lib.get("path")).and_then(Item::as_str) {
        None | Some("src/lib.rs") => Ok(Layout::Template),
        Some(LIB_PATH) => Ok(Layout::Structured),
        Some(other) => {
            bail!("Cargo.toml sets `[lib] path = \"{other}\"`; only the default `src/lib.rs` layout can be converted")
        }
    }
}

/// Returns the new manifest. `has_main` says whether `src/main.rs` exists.
pub fn update(manifest: &str, has_main: bool) -> Result<String> {
    let mut doc: DocumentMut = manifest.parse().context("could not parse Cargo.toml")?;
    let package = doc
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(Item::as_str)
        .context("Cargo.toml has no `[package] name`")?
        .to_owned();

    let lib = doc.entry("lib").or_insert_with(|| Item::Table(Table::new()));
    let lib = lib.as_table_mut().context("`lib` in Cargo.toml is not a table")?;
    lib.insert("path", value(LIB_PATH));
    let lib_position = lib.position();

    if has_main {
        let bins = doc
            .entry("bin")
            .or_insert_with(|| Item::ArrayOfTables(ArrayOfTables::new()));
        let bins = bins
            .as_array_of_tables_mut()
            .context("`bin` in Cargo.toml is not an array of tables")?;
        let existing = bins.iter_mut().find(|bin| {
            let path = bin.get("path").and_then(Item::as_str);
            let name = bin.get("name").and_then(Item::as_str);
            path == Some("src/main.rs") || (path.is_none() && name == Some(package.as_str()))
        });
        match existing {
            Some(bin) => {
                bin.insert("path", value(MAIN_PATH));
            }
            None => {
                let mut bin = Table::new();
                bin.insert("name", value(package));
                bin.insert("path", value(MAIN_PATH));
                bins.push(bin);
                place_bins_after_lib(&mut doc, lib_position);
            }
        }
    }

    Ok(doc.to_string())
}

/// New tables go to the end of the file; keep `[[bin]]` right after `[lib]`.
fn place_bins_after_lib(doc: &mut DocumentMut, lib_position: Option<isize>) {
    let Some(lib_position) = lib_position else { return };
    let root = doc.as_table_mut();
    let bin_count = root
        .get("bin")
        .and_then(Item::as_array_of_tables)
        .map_or(0, ArrayOfTables::len) as isize;

    for (key, item) in root.iter_mut() {
        if key != "bin" {
            shift_item(item, lib_position, bin_count);
        }
    }

    if let Some(Item::ArrayOfTables(bins)) = root.get_mut("bin") {
        for (i, bin) in bins.iter_mut().enumerate() {
            bin.set_position(Some(lib_position + 1 + i as isize));
        }
    }
}

fn shift_item(item: &mut Item, after: isize, by: isize) {
    match item {
        Item::Table(table) => {
            if let Some(position) = table.position().filter(|p| *p > after) {
                table.set_position(Some(position + by));
            }
            for (_, child) in table.iter_mut() {
                shift_item(child, after, by);
            }
        }
        Item::ArrayOfTables(array) => {
            for table in array.iter_mut() {
                if let Some(position) = table.position().filter(|p| *p > after) {
                    table.set_position(Some(position + by));
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = r#"[package]
name = "rust-crud"
version = "0.1.0"

# Keep `app` as the library name when renaming the package.
[lib]
name = "app"

[dependencies]
serde = "1"

[profile.dev]
debug = "line-tables-only"
"#;

    #[test]
    fn points_lib_and_bin_at_bootstrap() {
        let out = update(TEMPLATE, true).unwrap();
        assert!(matches!(layout(&out).unwrap(), Layout::Structured));
        let lib = out.find("[lib]").unwrap();
        let bin = out.find("[[bin]]").unwrap();
        let deps = out.find("[dependencies]").unwrap();
        assert!(lib < bin && bin < deps, "{out}");
        assert!(out.contains("name = \"app\"\npath = \"bootstrap/lib.rs\""), "{out}");
        assert!(
            out.contains("[[bin]]\nname = \"rust-crud\"\npath = \"bootstrap/main.rs\""),
            "{out}"
        );
        assert!(out.contains("# Keep `app` as the library name"), "{out}");
    }

    #[test]
    fn updates_an_existing_bin() {
        let manifest = format!("{TEMPLATE}\n[[bin]]\nname = \"rust-crud\"\n");
        let out = update(&manifest, true).unwrap();
        assert_eq!(out.matches("[[bin]]").count(), 1, "{out}");
        assert!(out.contains("path = \"bootstrap/main.rs\""), "{out}");
    }

    #[test]
    fn refuses_custom_lib_paths() {
        assert!(layout("[package]\nname='x'\n[lib]\npath='lib/x.rs'\n").is_err());
    }
}
