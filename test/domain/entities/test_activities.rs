use chrono::Utc;

use crate::domain::entities::activity::Activity;

#[test]
fn should_know_activities() {
    let id = 1;
    let client_id = 1;
    let activity_type = String::from("dev challenge");
    let description = String::from("project nowswer");
    let created_at = Utc::now();

    let activity = Activity::make(
        id,
        client_id,
        activity_type.clone(),
        description.clone(),
        created_at,
    )
    .expect("activity should be created");

    assert_eq!(activity.id, id);
    assert_eq!(activity.client_id, client_id);
    assert_eq!(activity.activity_type, activity_type);
    assert_eq!(activity.description, description);
    assert_eq!(activity.created_at, created_at);
}
