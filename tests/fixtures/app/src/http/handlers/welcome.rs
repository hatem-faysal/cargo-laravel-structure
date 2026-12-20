use crate::services::payment_service;

pub fn show() -> String {
    format!("welcome {}", payment_service::charge())
}
