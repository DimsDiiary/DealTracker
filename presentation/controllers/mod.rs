pub mod activity_controller;
pub mod client_controller;
pub mod order_controller;
pub mod payment_controller;

pub fn resolve_next_id(explicit: Option<u32>, ids: impl Iterator<Item = u32>) -> u32 {
    explicit.unwrap_or_else(|| ids.max().unwrap_or(0) + 1)
}

pub fn require_non_empty(value: &str, field: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err(format!("{field} cannot be empty"));
    }
    Ok(())
}
