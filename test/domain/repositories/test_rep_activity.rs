use std::collections::HashMap;
use std::sync::Mutex;

use chrono::Utc;

use crate::domain::entities::activity::Activity;
use crate::domain::repositories::activity_repository::ActivityRepository;

struct InMemoryActivityRepository {
    storage: Mutex<HashMap<u32, Activity>>,
}

impl InMemoryActivityRepository {
    fn new() -> Self {
        Self {
            storage: Mutex::new(HashMap::new()),
        }
    }
}

impl ActivityRepository for InMemoryActivityRepository {
    fn save(&self, activity: &Activity) -> Result<(), String> {
        let mut store = self.storage.lock().map_err(|e| e.to_string())?;
        if store.contains_key(&activity.id) {
            return Err(format!("Activity with id {} already exists", activity.id));
        }
        store.insert(activity.id, activity.clone());
        Ok(())
    }

    fn find_by_id(&self, id: u32) -> Result<Option<Activity>, String> {
        let store = self.storage.lock().map_err(|e| e.to_string())?;
        Ok(store.get(&id).cloned())
    }

    fn find_all(&self) -> Result<Vec<Activity>, String> {
        let store = self.storage.lock().map_err(|e| e.to_string())?;
        Ok(store.values().cloned().collect())
    }

    fn find_by_client_id(&self, client_id: u32) -> Result<Vec<Activity>, String> {
        let store = self.storage.lock().map_err(|e| e.to_string())?;
        Ok(store
            .values()
            .filter(|activity| activity.client_id == client_id)
            .cloned()
            .collect())
    }

    fn update(&self, activity: &Activity) -> Result<(), String> {
        let mut store = self.storage.lock().map_err(|e| e.to_string())?;
        if !store.contains_key(&activity.id) {
            return Err(format!("Activity with id {} not found", activity.id));
        }
        store.insert(activity.id, activity.clone());
        Ok(())
    }

    fn delete(&self, id: u32) -> Result<(), String> {
        let mut store = self.storage.lock().map_err(|e| e.to_string())?;
        store
            .remove(&id)
            .map(|_| ())
            .ok_or_else(|| format!("Activity with id {} not found", id))
    }
}

fn create_test_repository() -> impl ActivityRepository {
    InMemoryActivityRepository::new()
}

fn create_test_activity(id: u32, client_id: u32) -> Activity {
    Activity::make(
        id,
        client_id,
        String::from("Call"),
        String::from("Discussed project scope"),
        Utc::now(),
    )
    .expect("valid test activity")
}

#[test]
fn should_save_activity() {
    let repository = create_test_repository();
    let activity = create_test_activity(1, 1);

    let result = repository.save(&activity);

    assert!(result.is_ok());
    assert_eq!(repository.find_by_id(1).unwrap(), Some(activity));
}

#[test]
fn should_find_activity_by_id() {
    let repository = create_test_repository();
    let activity = create_test_activity(1, 1);
    repository.save(&activity).unwrap();

    let result = repository.find_by_id(1).unwrap();

    assert_eq!(result, Some(activity));
}

#[test]
fn should_return_none_for_unknown_id() {
    let repository = create_test_repository();

    let result = repository.find_by_id(999).unwrap();

    assert_eq!(result, None);
}

#[test]
fn should_find_all_activities() {
    let repository = create_test_repository();
    let activity1 = create_test_activity(1, 1);
    let activity2 = create_test_activity(2, 2);
    repository.save(&activity1).unwrap();
    repository.save(&activity2).unwrap();

    let result = repository.find_all().unwrap();

    assert_eq!(result.len(), 2);
}

#[test]
fn should_find_activities_by_client_id() {
    let repository = create_test_repository();
    let activity1 = create_test_activity(1, 1);
    let activity2 = create_test_activity(2, 1);
    let activity3 = create_test_activity(3, 2);
    repository.save(&activity1).unwrap();
    repository.save(&activity2).unwrap();
    repository.save(&activity3).unwrap();

    let result = repository.find_by_client_id(1).unwrap();

    assert_eq!(result.len(), 2);
    assert!(result.iter().all(|activity| activity.client_id == 1));
}

#[test]
fn should_update_activity() {
    let repository = create_test_repository();
    let activity = create_test_activity(1, 1);
    repository.save(&activity).unwrap();

    let updated = Activity::make(
        activity.id,
        activity.client_id,
        String::from("Meeting"),
        String::from("Signed contract"),
        activity.created_at,
    )
    .expect("valid updated activity");
    repository.update(&updated).unwrap();

    let result = repository.find_by_id(1).unwrap();
    assert_eq!(result, Some(updated));
}

#[test]
fn should_delete_activity() {
    let repository = create_test_repository();
    let activity = create_test_activity(1, 1);
    repository.save(&activity).unwrap();

    let result = repository.delete(1);

    assert!(result.is_ok());
    assert_eq!(repository.find_by_id(1).unwrap(), None);
}
