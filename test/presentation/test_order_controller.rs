use chrono::Utc;

use crate::application::dtos::client_dto::CreateClientDto;
use crate::application::dtos::order_dto::{CreateOrderDto, UpdateOrderDto};
use crate::infrastructure::config::database_config::DatabaseConfig;
use crate::infrastructure::services::app_state::AppState;
use crate::presentation::controllers::client_controller::create_client;
use crate::presentation::controllers::order_controller::{
    create_order, delete_order, get_order, list_orders, list_orders_by_client, update_order,
};

#[test]
fn order_controller_crud_and_validation() {
    let state = AppState::from_sqlite_config(&DatabaseConfig::in_memory()).unwrap();

    assert!(create_order(
        &state,
        CreateOrderDto {
            id: None,
            client_id: 99,
            service: String::from("Website"),
            description: String::from("Landing page"),
            total_amount: 1000,
            status: true,
            due_date: None,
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

    let order = create_order(
        &state,
        CreateOrderDto {
            id: None,
            client_id: client.id,
            service: String::from("SaaS Website"),
            description: String::from("Landing page"),
            total_amount: 1500,
            status: true,
            due_date: None,
        },
    )
    .unwrap();
    assert_eq!(order.id, 1);
    assert_eq!(list_orders(&state).unwrap().len(), 1);
    assert_eq!(list_orders_by_client(&state, client.id).unwrap().len(), 1);

    let updated = update_order(
        &state,
        UpdateOrderDto {
            id: order.id,
            client_id: client.id,
            service: String::from("Full CRM"),
            description: String::from("Updated scope"),
            total_amount: 3000,
            status: false,
            due_date: Utc::now(),
        },
    )
    .unwrap();
    assert_eq!(updated.service, "Full CRM");
    assert_eq!(updated.total_amount, 3000);

    delete_order(&state, order.id).unwrap();
    assert_eq!(get_order(&state, order.id).unwrap(), None);
}
