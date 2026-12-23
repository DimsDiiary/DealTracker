use chrono::Utc;

use crate::domain::entities::client::Client;
use crate::domain::entities::order::Order;
use crate::domain::entities::payment::Payment;
use crate::infrastructure::config::database_config::DatabaseConfig;
use crate::infrastructure::services::app_state::AppState;

fn seed_client_and_order(state: &AppState, client_id: u32, order_id: u32) {
    let now = Utc::now();
    state
        .clients
        .save(&Client::new(
            client_id,
            format!("Client {client_id}"),
            String::from("0332455"),
            format!("c{client_id}@gmail.com"),
            String::from("Donera"),
            true,
            now,
        ))
        .unwrap();
    state
        .orders
        .save(&Order::new(
            order_id,
            client_id,
            String::from("API Build"),
            String::from("REST backend"),
            5000,
            true,
            now,
            now,
        ))
        .unwrap();
}

fn make_payment(id: u32, order_id: u32) -> Payment {
    Payment::make(
        id,
        order_id,
        1500,
        String::from("visa"),
        Utc::now(),
        format!("REF-{id}"),
    )
    .unwrap()
}

#[test]
fn sqlite_payment_crud_and_foreign_key_work() {
    let state = AppState::from_sqlite_config(&DatabaseConfig::in_memory()).unwrap();
    seed_client_and_order(&state, 1, 1);

    assert!(state.payments.save(&make_payment(1, 999)).is_err());

    let p1 = make_payment(1, 1);
    let p2 = make_payment(2, 1);
    state.payments.save(&p1).unwrap();
    state.payments.save(&p2).unwrap();

    assert_eq!(state.payments.find_by_id(1).unwrap(), Some(p1.clone()));
    assert_eq!(state.payments.find_all().unwrap().len(), 2);
    assert_eq!(state.payments.find_by_order_id(1).unwrap().len(), 2);

    let updated = Payment::make(
        1,
        1,
        2500,
        String::from("bank_transfer"),
        p1.payment_at,
        String::from("REF-UPD"),
    )
    .unwrap();
    state.payments.update(&updated).unwrap();
    assert_eq!(state.payments.find_by_id(1).unwrap(), Some(updated));

    state.payments.delete(1).unwrap();
    assert_eq!(state.payments.find_by_id(1).unwrap(), None);
}
