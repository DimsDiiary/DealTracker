use chrono::Utc;

use crate::domain::entities::activity::Activity;
use crate::domain::entities::client::Client;
use crate::infrastructure::config::database_config::DatabaseConfig;
use crate::infrastructure::services::app_state::AppState;

fn seed_client(state: &AppState, id: u32) {
    state
        .clients
        .save(&Client::new(
            id,
            format!("Client {id}"),
            String::from("0332455"),
            format!("c{id}@gmail.com"),
            String::from("Donera"),
            true,
            Utc::now(),
        ))
        .unwrap();
}

fn make_activity(id: u32, client_id: u32) -> Activity {
    Activity::make(
        id,
        client_id,
        String::from("Call"),
        String::from("Follow-up call"),
        Utc::now(),
    )
    .unwrap()
}

#[test]
fn sqlite_activity_crud_and_foreign_key_work() {
    let state = AppState::from_sqlite_config(&DatabaseConfig::in_memory()).unwrap();
    seed_client(&state, 1);

    assert!(state.activities.save(&make_activity(1, 999)).is_err());

    let a1 = make_activity(1, 1);
    let a2 = make_activity(2, 1);
    state.activities.save(&a1).unwrap();
    state.activities.save(&a2).unwrap();

    assert_eq!(state.activities.find_by_id(1).unwrap(), Some(a1.clone()));
    assert_eq!(state.activities.find_all().unwrap().len(), 2);
    assert_eq!(state.activities.find_by_client_id(1).unwrap().len(), 2);

    let updated = Activity::make(
        1,
        1,
        String::from("Meeting"),
        String::from("Signed agreement"),
        a1.created_at,
    )
    .unwrap();
    state.activities.update(&updated).unwrap();
    assert_eq!(state.activities.find_by_id(1).unwrap(), Some(updated));

    state.activities.delete(1).unwrap();
    assert_eq!(state.activities.find_by_id(1).unwrap(), None);
}
