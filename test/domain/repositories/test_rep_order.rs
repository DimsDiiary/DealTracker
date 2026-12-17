use std::collections::HashMap;
use std::sync::Mutex;

use chrono::Utc;

use crate::domain::entities::order::Order;
use crate::domain::repositories::order_repository::OrderRepository;

struct InMemoryOrderRepository {
    storage: Mutex<HashMap<u32, Order>>,
}

impl InMemoryOrderRepository {
    fn new() -> Self {
        Self {
            storage: Mutex::new(HashMap::new()),
        }
    }
}

impl OrderRepository for InMemoryOrderRepository {
    fn save(&self, order: &Order) -> Result<(), String> {
        let mut store = self.storage.lock().map_err(|e| e.to_string())?;
        if store.contains_key(&order.id) {
            return Err(format!("Order with id {} already exists", order.id));
        }
        store.insert(order.id, order.clone());
        Ok(())
    }

    fn find_by_id(&self, id: u32) -> Result<Option<Order>, String> {
        let store = self.storage.lock().map_err(|e| e.to_string())?;
        Ok(store.get(&id).cloned())
    }

    fn find_all(&self) -> Result<Vec<Order>, String> {
        let store = self.storage.lock().map_err(|e| e.to_string())?;
        Ok(store.values().cloned().collect())
    }

    fn find_by_client_id(&self, client_id: u32) -> Result<Vec<Order>, String> {
        let store = self.storage.lock().map_err(|e| e.to_string())?;
        Ok(store
            .values()
            .filter(|order| order.client_id == client_id)
            .cloned()
            .collect())
    }

    fn update(&self, order: &Order) -> Result<(), String> {
        let mut store = self.storage.lock().map_err(|e| e.to_string())?;
        if !store.contains_key(&order.id) {
            return Err(format!("Order with id {} not found", order.id));
        }
        store.insert(order.id, order.clone());
        Ok(())
    }

    fn delete(&self, id: u32) -> Result<(), String> {
        let mut store = self.storage.lock().map_err(|e| e.to_string())?;
        store
            .remove(&id)
            .map(|_| ())
            .ok_or_else(|| format!("Order with id {} not found", id))
    }
}

// Removed `#[test]` from this helper (helpers cannot return values as tests) and backed it with an in-memory fake.
fn create_test_repository() -> impl OrderRepository {
    InMemoryOrderRepository::new()
}

// Matched `Order::new` types (`u32` IDs, `String` description, `bool` status, and timestamps).
fn create_test_order(id: u32, client_id: u32) -> Order {
    let now = Utc::now();
    Order::new(
        id,
        client_id,
        String::from("Website development"),
        String::from("Landing page"),
        200_000,
        true,
        now,
        now,
    )
}

#[test]
fn should_save_order() {
    let repository = create_test_repository();
    let order = create_test_order(1, 1);

    let result = repository.save(&order);

    assert!(result.is_ok());
    assert_eq!(repository.find_by_id(1).unwrap(), Some(order));
}

#[test]
fn should_find_order_by_id() {
    let repository = create_test_repository();
    let order = create_test_order(1, 1);
    repository.save(&order).unwrap();

    let result = repository.find_by_id(1).unwrap();

    assert_eq!(result, Some(order));
}

#[test]
fn should_return_none_for_unknown_id() {
    let repository = create_test_repository();

    let result = repository.find_by_id(999).unwrap();

    assert_eq!(result, None);
}

#[test]
fn should_find_all_orders() {
    let repository = create_test_repository();
    let order1 = create_test_order(1, 1);
    let order2 = create_test_order(2, 2);
    repository.save(&order1).unwrap();
    repository.save(&order2).unwrap();

    let result = repository.find_all().unwrap();

    assert_eq!(result.len(), 2);
}

#[test]
fn should_find_orders_by_client_id() {
    let repository = create_test_repository();
    let order1 = create_test_order(1, 1);
    let order2 = create_test_order(2, 1);
    let order3 = create_test_order(3, 2);
    repository.save(&order1).unwrap();
    repository.save(&order2).unwrap();
    repository.save(&order3).unwrap();

    let result = repository.find_by_client_id(1).unwrap();

    assert_eq!(result.len(), 2);
    assert!(result.iter().all(|order| order.client_id == 1));
}

#[test]
fn should_update_order() {
    let repository = create_test_repository();
    let order = create_test_order(1, 1);
    repository.save(&order).unwrap();

    let updated = Order::new(
        order.id,
        order.client_id,
        String::from("Full-stack SaaS"),
        order.description,
        350_000,
        false,
        order.created_at,
        order.due_date,
    );
    repository.update(&updated).unwrap();

    let result = repository.find_by_id(1).unwrap();
    assert_eq!(result, Some(updated));
}

#[test]
fn should_delete_order() {
    let repository = create_test_repository();
    let order = create_test_order(1, 1);
    repository.save(&order).unwrap();

    let result = repository.delete(1);

    assert!(result.is_ok());
    assert_eq!(repository.find_by_id(1).unwrap(), None);
}
