use std::collections::HashMap;
use std::sync::Mutex;

use chrono::Utc;

use crate::domain::entities::client::Client;
use crate::domain::repositories::client_repository::ClientRepository;

// In-memory test fake implementing `ClientRepository` so tests stay independent of a database.
struct InMemoryClientRepository {
    storage: Mutex<HashMap<u32, Client>>,
}

impl InMemoryClientRepository {
    fn new() -> Self {
        Self {
            storage: Mutex::new(HashMap::new()),
        }
    }
}

impl ClientRepository for InMemoryClientRepository {
    fn save(&self, client: &Client) -> Result<(), String> {
        let mut store = self.storage.lock().map_err(|e| e.to_string())?;
        if store.contains_key(&client.id) {
            return Err(format!("Client with id {} already exists", client.id));
        }
        store.insert(client.id, client.clone());
        Ok(())
    }

    fn find_by_id(&self, id: u32) -> Result<Option<Client>, String> {
        let store = self.storage.lock().map_err(|e| e.to_string())?;
        Ok(store.get(&id).cloned())
    }

    fn find_all(&self) -> Result<Vec<Client>, String> {
        let store = self.storage.lock().map_err(|e| e.to_string())?;
        Ok(store.values().cloned().collect())
    }

    fn update(&self, client: &Client) -> Result<(), String> {
        let mut store = self.storage.lock().map_err(|e| e.to_string())?;
        if !store.contains_key(&client.id) {
            return Err(format!("Client with id {} not found", client.id));
        }
        store.insert(client.id, client.clone());
        Ok(())
    }

    fn delete(&self, id: u32) -> Result<(), String> {
        let mut store = self.storage.lock().map_err(|e| e.to_string())?;
        store
            .remove(&id)
            .map(|_| ())
            .ok_or_else(|| format!("Client with id {} not found", id))
    }
}

fn create_test_repository() -> impl ClientRepository {
    InMemoryClientRepository::new()
}

// Separate helper for building a `Client` (Rust doesn't allow overloading `create_test_repository`), using `u32` id to match `Client`.
fn create_test_client(id: u32, name: &str) -> Client {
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
fn should_save_client() {
    let repository = create_test_repository();
    let client = create_test_client(1, "John");

    let save_result = repository.save(&client);

    assert!(save_result.is_ok());
    assert_eq!(repository.find_by_id(1).unwrap(), Some(client));
}

#[test]
fn should_find_client_by_id() {
    let repository = create_test_repository();
    let first = create_test_client(1, "John");
    let second = create_test_client(2, "Jane");
    repository.save(&first).unwrap();
    repository.save(&second).unwrap();

    let result = repository.find_by_id(2).unwrap();

    assert_eq!(result, Some(second));
}

#[test]
fn should_return_none_for_unknown_id() {
    let repository = create_test_repository();

    let result = repository.find_by_id(999).unwrap();

    assert_eq!(result, None);
}

#[test]
fn should_update_client() {
    let repository = create_test_repository();
    let client = create_test_client(1, "John");
    repository.save(&client).unwrap();

    // Actually modify the client and call `update` instead of repeating `save`.
    let updated = Client::new(
        client.id,
        String::from("Jane"),
        client.phone,
        client.email,
        client.company,
        false,
        client.created_at,
    );
    repository.update(&updated).unwrap();

    let result = repository.find_by_id(1).unwrap();

    assert_eq!(result, Some(updated));
}

#[test]
fn should_delete_client() {
    let repository = create_test_repository();
    let client = create_test_client(1, "John");
    repository.save(&client).unwrap();

    repository.delete(1).unwrap();

    let result = repository.find_by_id(1).unwrap();
    assert_eq!(result, None);
}
