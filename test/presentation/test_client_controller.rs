use crate::application::dtos::client_dto::{CreateClientDto, UpdateClientDto};
use crate::infrastructure::config::database_config::DatabaseConfig;
use crate::infrastructure::services::app_state::AppState;
use crate::presentation::controllers::client_controller::{
    create_client, delete_client, get_client, list_clients, update_client,
};

#[test]
fn client_controller_crud_and_validation() {
    let state = AppState::from_sqlite_config(&DatabaseConfig::in_memory()).unwrap();

    assert!(create_client(
        &state,
        CreateClientDto {
            id: None,
            name: String::from("   "),
            phone: String::from("0332455"),
            email: String::from("bob@gmail.com"),
            company: String::from("Donera"),
            status: true,
        }
    )
    .is_err());

    let created = create_client(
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
    assert_eq!(created.id, 1);

    let all = list_clients(&state).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(get_client(&state, 1).unwrap(), Some(created));

    let updated = update_client(
        &state,
        UpdateClientDto {
            id: 1,
            name: String::from("Bob Updated"),
            phone: String::from("0999999"),
            email: String::from("bob2@gmail.com"),
            company: String::from("Donera LLC"),
            status: false,
        },
    )
    .unwrap();
    assert_eq!(updated.name, "Bob Updated");
    assert!(!updated.status);

    delete_client(&state, 1).unwrap();
    assert_eq!(get_client(&state, 1).unwrap(), None);
}
