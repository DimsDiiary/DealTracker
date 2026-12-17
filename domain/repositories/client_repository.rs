use crate::domain::entities::client::Client;

pub trait ClientRepository {
    fn save(&self, client: &Client) -> Result<(), String>;
    fn find_by_id(&self, id: u32) -> Result<Option<Client>, String>;
    fn find_all(&self) -> Result<Vec<Client>, String>;
    fn update(&self, client: &Client) -> Result<(), String>;
    fn delete(&self, id: u32) -> Result<(), String>;
}
