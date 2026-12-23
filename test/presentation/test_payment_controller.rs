use crate::application::dtos::client_dto::CreateClientDto;
use crate::application::dtos::order_dto::CreateOrderDto;
use crate::application::dtos::payment_dto::{CreatePaymentDto, UpdatePaymentDto};
use crate::infrastructure::config::database_config::DatabaseConfig;
use crate::infrastructure::services::app_state::AppState;
use crate::presentation::controllers::client_controller::create_client;
use crate::presentation::controllers::order_controller::create_order;
use crate::presentation::controllers::payment_controller::{
    delete_payment, get_payment, list_payments, list_payments_by_order, make_payment,
    update_payment,
};

#[test]
fn payment_controller_crud_and_validation() {
    let state = AppState::from_sqlite_config(&DatabaseConfig::in_memory()).unwrap();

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
            total_amount: 2000,
            status: true,
            due_date: None,
        },
    )
    .unwrap();

    assert!(make_payment(
        &state,
        CreatePaymentDto {
            id: None,
            order_id: order.id,
            amount: 0,
            payment_method: String::from("visa"),
            reference: String::from("REF-0"),
        }
    )
    .is_err());

    let payment = make_payment(
        &state,
        CreatePaymentDto {
            id: None,
            order_id: order.id,
            amount: 1000,
            payment_method: String::from("visa"),
            reference: String::from("REF-1"),
        },
    )
    .unwrap();
    assert_eq!(payment.id, 1);
    assert_eq!(list_payments(&state).unwrap().len(), 1);
    assert_eq!(list_payments_by_order(&state, order.id).unwrap().len(), 1);

    let updated = update_payment(
        &state,
        UpdatePaymentDto {
            id: payment.id,
            order_id: order.id,
            amount: 2000,
            payment_method: String::from("bank_transfer"),
            reference: String::from("REF-2"),
        },
    )
    .unwrap();
    assert_eq!(updated.amount, 2000);
    assert_eq!(updated.payment_method, "bank_transfer");

    delete_payment(&state, payment.id).unwrap();
    assert_eq!(get_payment(&state, payment.id).unwrap(), None);
}
