use crate::application::dtos::activity_dto::{CreateActivityDto, UpdateActivityDto};
use crate::application::dtos::client_dto::CreateClientDto;
use crate::infrastructure::config::database_config::DatabaseConfig;
use crate::infrastructure::services::app_state::AppState;
use crate::presentation::controllers::activity_controller::{
    create_activity, delete_activity, get_activity, list_activities, list_activities_by_client,
    update_activity,
};
use crate::presentation::controllers::client_controller::create_client;

#[test]
fn activity_controller_crud_and_validation() {
    let state = AppState::from_sqlite_config(&DatabaseConfig::in_memory()).unwrap();

    assert!(create_activity(
        &state,
        CreateActivityDto {
            id: None,
            client_id: 99,
            activity_type: String::from("Call"),
            description: String::from("Intro"),
        }
    )
    .is_err());

    let client = create_client(
        &state,
        CreateClientDto {
            id: None,
            name: String::from("Bob"),
            phone: String::from("0332455"),
            email: String::from("bob@gmail.com"),
            company: String::from("Donera"),
            status: true,
        },
    )
    .unwrap();

    let activity = create_activity(
        &state,
        CreateActivityDto {
            id: None,
            client_id: client.id,
            activity_type: String::from("Call"),
            description: String::from("Discussed contract"),
        },
    )
    .unwrap();
    assert_eq!(activity.id, 1);
    assert_eq!(list_activities(&state).unwrap().len(), 1);
    assert_eq!(list_activities_by_client(&state, client.id).unwrap().len(), 1);

    let updated = update_activity(
        &state,
        UpdateActivityDto {
            id: activity.id,
            client_id: client.id,
            activity_type: String::from("Meeting"),
            description: String::from("Signed contract"),
        },
    )
    .unwrap();
    assert_eq!(updated.activity_type, "Meeting");

    delete_activity(&state, activity.id).unwrap();
    assert_eq!(get_activity(&state, activity.id).unwrap(), None);
}
