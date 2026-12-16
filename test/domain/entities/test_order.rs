// ============================================================================
// Review & fix summary (great improvement over `test_client.rs`!):
// ============================================================================
// 1. Missing `Order` import: added `use crate::domain::entities::order::Order;`
//    so Rust knows where `Order` comes from.
// 2. Everything else in your syntax, types (`Utc::now()`, `bool`, `String`),
//    `Order::new(...)`, and `assert_eq!` checks was already correct!
// 3. Tip for later: in real tests you may want `due_date` in the future
//    (e.g. `Utc::now() + chrono::Duration::days(7)`), and consider an enum for
//    `status` (e.g. `Pending`, `Completed`) if an order has more than 2 states.
// ============================================================================

use chrono::Utc;

// Import `Order` from the domain entities module.
use crate::domain::entities::order::Order;

#[test]
fn should_have_order() {
    let id = 1;
    let client_id = 1;
    let service = String::from("sass website");
    let description = String::from("make a landing page");
    let total_amount = 1000;
    let status = true;
    let created_at = Utc::now();
    let due_date = Utc::now();

    let order = Order::new(
        id,
        client_id,
        service,
        description,
        total_amount,
        status,
        created_at,
        due_date,
    );

    assert_eq!(order.id, 1);
    assert_eq!(order.client_id, 1);
    assert_eq!(order.service, "sass website");
    assert_eq!(order.description, "make a landing page");
    assert_eq!(order.total_amount, 1000);
    assert_eq!(order.status, true);
    assert_eq!(order.created_at, created_at);
    assert_eq!(order.due_date, due_date);
}
