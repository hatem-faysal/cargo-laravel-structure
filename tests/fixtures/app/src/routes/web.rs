use crate::http::{handlers, middleware};

pub fn home() -> String {
    handlers::welcome::show()
}

pub fn welcome() -> String {
    middleware::welcome_page::show()
}
