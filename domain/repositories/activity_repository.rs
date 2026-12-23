use crate::domain::entities::activity::Activity;

pub trait ActivityRepository {
    fn save(&self, activity: &Activity) -> Result<(), String>;
    fn find_by_id(&self, id: u32) -> Result<Option<Activity>, String>;
    fn find_all(&self) -> Result<Vec<Activity>, String>;
    fn find_by_client_id(&self, client_id: u32) -> Result<Vec<Activity>, String>;
    fn update(&self, activity: &Activity) -> Result<(), String>;
    fn delete(&self, id: u32) -> Result<(), String>;
}
