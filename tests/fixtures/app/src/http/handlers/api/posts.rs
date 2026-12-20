pub fn index() -> &'static str {
    include_str!("../../../services/posts.txt").trim_ascii()
}
