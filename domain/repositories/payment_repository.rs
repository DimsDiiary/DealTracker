use crate::domain::entities::payment::Payment;

pub trait PaymentRepository {
    fn save(&self, payment: &Payment) -> Result<(), String>;
    fn find_by_id(&self, id: u32) -> Result<Option<Payment>, String>;
    fn find_all(&self) -> Result<Vec<Payment>, String>;
    fn find_by_order_id(&self, order_id: u32) -> Result<Vec<Payment>, String>;
    fn update(&self, payment: &Payment) -> Result<(), String>;
    fn delete(&self, id: u32) -> Result<(), String>;
}
