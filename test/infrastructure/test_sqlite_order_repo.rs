use chrono::Utc;

use crate::domain::entities::client::Client;
use crate::domain::entities::order::Order;
use crate::infrastructure::config::database_config::DatabaseConfig;
use crate::infrastructure::services::app_state::AppState;

fn seed_client(state: &AppState, id: u32) {
    let client = Client::new(
        id,
        format!("Client {id}"),
        String::from("0332455"),
        format!("c{id}@gmail.com"),
        String::from("Donera"),
        true,
        Utc::now(),
    );
    state.clients.save(&client).unwrap();
}

fn make_order(id: u32, client_id: u32) -> Order {
    let now = Utc::now();
    Order::new(
        id,
        client_id,
        String::from("SaaS Website"),
        String::from("Landing page"),
        200_000,
        true,
        now,
        now,
    )
}

#[test]
fn sqlite_order_crud_and_foreign_key_work() {
    let state = AppState::from_sqlite_config(&DatabaseConfig::in_memory()).unwrap();
    seed_client(&state, 1);
    seed_client(&state, 2);

    assert!(state.orders.save(&make_order(1, 999)).is_err());

    let o1 = make_order(1, 1);
    let o2 = make_order(2, 1);
    let o3 = make_order(3, 2);
    state.orders.save(&o1).unwrap();
    state.orders.save(&o2).unwrap();
    state.orders.save(&o3).unwrap();

    assert_eq!(state.orders.find_by_id(1).unwrap(), Some(o1.clone()));
    assert_eq!(state.orders.find_all().unwrap().len(), 3);
    assert_eq!(state.orders.find_by_client_id(1).unwrap().len(), 2);

    let updated = Order::new(
        1,
        1,
        String::from("Updated Service"),
        o1.description,
        350_000,
        false,
        o1.created_at,
        o1.due_date,
    );
    state.orders.update(&updated).unwrap();
    assert_eq!(state.orders.find_by_id(1).unwrap(), Some(updated));

    state.orders.delete(1).unwrap();
    assert_eq!(state.orders.find_by_id(1).unwrap(), None);
}
