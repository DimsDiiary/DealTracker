use std::collections::HashMap;
use std::sync::Mutex;

use chrono::Utc;

use crate::domain::entities::payment::Payment;
use crate::domain::repositories::payment_repository::PaymentRepository;

struct InMemoryPaymentRepository {
    storage: Mutex<HashMap<u32, Payment>>,
}

impl InMemoryPaymentRepository {
    fn new() -> Self {
        Self {
            storage: Mutex::new(HashMap::new()),
        }
    }
}

impl PaymentRepository for InMemoryPaymentRepository {
    fn save(&self, payment: &Payment) -> Result<(), String> {
        let mut store = self.storage.lock().map_err(|e| e.to_string())?;
        if store.contains_key(&payment.id) {
            return Err(format!("Payment with id {} already exists", payment.id));
        }
        store.insert(payment.id, payment.clone());
        Ok(())
    }

    fn find_by_id(&self, id: u32) -> Result<Option<Payment>, String> {
        let store = self.storage.lock().map_err(|e| e.to_string())?;
        Ok(store.get(&id).cloned())
    }

    fn find_all(&self) -> Result<Vec<Payment>, String> {
        let store = self.storage.lock().map_err(|e| e.to_string())?;
        Ok(store.values().cloned().collect())
    }

    fn find_by_order_id(&self, order_id: u32) -> Result<Vec<Payment>, String> {
        let store = self.storage.lock().map_err(|e| e.to_string())?;
        Ok(store
            .values()
            .filter(|payment| payment.order_id == order_id)
            .cloned()
            .collect())
    }

    fn update(&self, payment: &Payment) -> Result<(), String> {
        let mut store = self.storage.lock().map_err(|e| e.to_string())?;
        if !store.contains_key(&payment.id) {
            return Err(format!("Payment with id {} not found", payment.id));
        }
        store.insert(payment.id, payment.clone());
        Ok(())
    }

    fn delete(&self, id: u32) -> Result<(), String> {
        let mut store = self.storage.lock().map_err(|e| e.to_string())?;
        store
            .remove(&id)
            .map(|_| ())
            .ok_or_else(|| format!("Payment with id {} not found", id))
    }
}

fn create_test_repository() -> impl PaymentRepository {
    InMemoryPaymentRepository::new()
}

fn create_test_payment(id: u32, order_id: u32) -> Payment {
    Payment::make(
        id,
        order_id,
        1000,
        String::from("visa"),
        Utc::now(),
        format!("REF-{}", id),
    )
    .expect("valid test payment")
}

#[test]
fn should_save_payment() {
    let repository = create_test_repository();
    let payment = create_test_payment(1, 1);

    let result = repository.save(&payment);

    assert!(result.is_ok());
    assert_eq!(repository.find_by_id(1).unwrap(), Some(payment));
}

#[test]
fn should_find_payment_by_id() {
    let repository = create_test_repository();
    let payment = create_test_payment(1, 1);
    repository.save(&payment).unwrap();

    let result = repository.find_by_id(1).unwrap();

    assert_eq!(result, Some(payment));
}

#[test]
fn should_return_none_for_unknown_id() {
    let repository = create_test_repository();

    let result = repository.find_by_id(999).unwrap();

    assert_eq!(result, None);
}

#[test]
fn should_find_all_payments() {
    let repository = create_test_repository();
    let payment1 = create_test_payment(1, 1);
    let payment2 = create_test_payment(2, 2);
    repository.save(&payment1).unwrap();
    repository.save(&payment2).unwrap();

    let result = repository.find_all().unwrap();

    assert_eq!(result.len(), 2);
}

#[test]
fn should_find_payments_by_order_id() {
    let repository = create_test_repository();
    let payment1 = create_test_payment(1, 1);
    let payment2 = create_test_payment(2, 1);
    let payment3 = create_test_payment(3, 2);
    repository.save(&payment1).unwrap();
    repository.save(&payment2).unwrap();
    repository.save(&payment3).unwrap();

    let result = repository.find_by_order_id(1).unwrap();

    assert_eq!(result.len(), 2);
    assert!(result.iter().all(|payment| payment.order_id == 1));
}

#[test]
fn should_update_payment() {
    let repository = create_test_repository();
    let payment = create_test_payment(1, 1);
    repository.save(&payment).unwrap();

    let updated = Payment::make(
        payment.id,
        payment.order_id,
        2500,
        String::from("bank_transfer"),
        payment.payment_at,
        String::from("REF-UPDATED"),
    )
    .expect("valid updated payment");
    repository.update(&updated).unwrap();

    let result = repository.find_by_id(1).unwrap();
    assert_eq!(result, Some(updated));
}

#[test]
fn should_delete_payment() {
    let repository = create_test_repository();
    let payment = create_test_payment(1, 1);
    repository.save(&payment).unwrap();

    let result = repository.delete(1);

    assert!(result.is_ok());
    assert_eq!(repository.find_by_id(1).unwrap(), None);
}
