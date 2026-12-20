pub fn run() -> &'static str {
    crate::http::handlers::api::posts::index()
}
