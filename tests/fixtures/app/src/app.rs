pub fn run() -> String {
    format!("{} {}", crate::routes::web::home(), crate::seeders::run())
}
