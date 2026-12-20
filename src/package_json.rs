//! `laravel dev` restarts the server through `nodemon --watch src`. After the
//! move, it has to watch the new folders instead.

/// Replaces every `--watch src` with one `--watch` per new top-level folder.
pub fn update(text: &str, folders: &[String]) -> String {
    let watch: Vec<String> = folders.iter().map(|folder| format!("--watch {folder}")).collect();
    let watch = watch.join(" ");

    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(found) = rest.find("--watch src") {
        let after = &rest[found + "--watch src".len()..];
        let ends_here = after
            .chars()
            .next()
            .is_none_or(|c| matches!(c, ' ' | '"' | '\'' | '\\'));
        out.push_str(&rest[..found]);
        out.push_str(if ends_here { &watch } else { "--watch src" });
        rest = after;
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watches_the_new_folders() {
        let folders = ["app", "bootstrap", "config", "routes"].map(String::from);
        let text = r#""dev:server": "nodemon --watch src --watch database/migrations --exec \"cargo run\"""#;
        let expected = r#""dev:server": "nodemon --watch app --watch bootstrap --watch config --watch routes --watch database/migrations --exec \"cargo run\"""#;
        assert_eq!(update(text, &folders), expected);
        assert_eq!(update("--watch src/x", &folders), "--watch src/x");
    }
}
