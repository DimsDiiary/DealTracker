use crate::domain::entities::order::Order;

pub trait OrderRepository {
    fn save(&self, order: &Order) -> Result<(), String>;
    fn find_by_id(&self, id: u32) -> Result<Option<Order>, String>;
    fn find_all(&self) -> Result<Vec<Order>, String>;
    fn find_by_client_id(&self, client_id: u32) -> Result<Vec<Order>, String>;
    fn update(&self, order: &Order) -> Result<(), String>;
    fn delete(&self, id: u32) -> Result<(), String>;
}
