use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::Utc;

use crate::domain::entities::client::Client;
use crate::domain::repositories::client_repository::ClientRepository;
use crate::infrastructure::config::database_config::DatabaseConfig;
use crate::infrastructure::persistence::sqlite_client_repository::SqliteClientRepository;
use crate::infrastructure::persistence::sqlite_connection::open_sqlite_connection;
use crate::infrastructure::services::app_state::AppState;

fn make_client(id: u32, name: &str) -> Client {
    Client::new(
        id,
        name.to_string(),
        String::from("0332455"),
        format!("{}@gmail.com", name.to_lowercase()),
        String::from("Donera"),
        true,
        Utc::now(),
    )
}

#[test]
fn sqlite_client_crud_works() {
    let conn = open_sqlite_connection(&DatabaseConfig::in_memory()).unwrap();
    let repo = SqliteClientRepository::new(conn);

    let c1 = make_client(1, "Bob");
    let c2 = make_client(2, "Alice");
    repo.save(&c1).unwrap();
    repo.save(&c2).unwrap();

    assert!(repo.save(&c1).is_err());
    assert_eq!(repo.find_by_id(1).unwrap(), Some(c1.clone()));
    assert_eq!(repo.find_by_id(999).unwrap(), None);
    assert_eq!(repo.find_all().unwrap().len(), 2);

    let updated = Client::new(
        1,
        String::from("Bobby"),
        c1.phone,
        c1.email,
        String::from("Acme"),
        false,
        c1.created_at,
    );
    repo.update(&updated).unwrap();
    assert_eq!(repo.find_by_id(1).unwrap(), Some(updated));
    assert!(repo.update(&make_client(77, "Ghost")).is_err());

    repo.delete(1).unwrap();
    assert_eq!(repo.find_by_id(1).unwrap(), None);
    assert!(repo.delete(1).is_err());
}

#[test]
fn sqlite_persists_to_local_file_across_reopen() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let db_path = std::env::temp_dir().join(format!("deal_tracker_test_{nanos}.db"));
    let config = DatabaseConfig::new(&db_path);

    let client = make_client(10, "Persisted");
    {
        let state = AppState::from_sqlite_config(&config).unwrap();
        state.clients.save(&client).unwrap();
    }

    {
        let reopened = AppState::from_sqlite_config(&config).unwrap();
        assert_eq!(reopened.clients.find_by_id(10).unwrap(), Some(client));
    }

    let _ = fs::remove_file(db_path);
}
