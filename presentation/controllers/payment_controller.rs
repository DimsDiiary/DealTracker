use chrono::Utc;
use tauri::State;

use crate::application::dtos::payment_dto::{CreatePaymentDto, PaymentDto, UpdatePaymentDto};
use crate::domain::entities::payment::Payment;
use crate::infrastructure::services::app_state::AppState;
use crate::presentation::controllers::resolve_next_id;

pub fn make_payment(state: &AppState, input: CreatePaymentDto) -> Result<PaymentDto, String> {
    if state.orders.find_by_id(input.order_id)?.is_none() {
        return Err(format!("Order with id {} not found", input.order_id));
    }

    let existing = state.payments.find_all()?;
    let id = resolve_next_id(input.id, existing.iter().map(|p| p.id));
    let payment = Payment::make(
        id,
        input.order_id,
        input.amount,
        input.payment_method,
        Utc::now(),
        input.reference,
    )?;
    state.payments.save(&payment)?;
    Ok(PaymentDto::from(&payment))
}

pub fn list_payments(state: &AppState) -> Result<Vec<PaymentDto>, String> {
    let payments = state.payments.find_all()?;
    Ok(payments.iter().map(PaymentDto::from).collect())
}

pub fn list_payments_by_order(
    state: &AppState,
    order_id: u32,
) -> Result<Vec<PaymentDto>, String> {
    let payments = state.payments.find_by_order_id(order_id)?;
    Ok(payments.iter().map(PaymentDto::from).collect())
}

pub fn get_payment(state: &AppState, id: u32) -> Result<Option<PaymentDto>, String> {
    let payment = state.payments.find_by_id(id)?;
    Ok(payment.as_ref().map(PaymentDto::from))
}

pub fn update_payment(state: &AppState, input: UpdatePaymentDto) -> Result<PaymentDto, String> {
    if state.orders.find_by_id(input.order_id)?.is_none() {
        return Err(format!("Order with id {} not found", input.order_id));
    }

    let existing = state
        .payments
        .find_by_id(input.id)?
        .ok_or_else(|| format!("Payment with id {} not found", input.id))?;

    let updated = Payment::make(
        input.id,
        input.order_id,
        input.amount,
        input.payment_method,
        existing.payment_at,
        input.reference,
    )?;
    state.payments.update(&updated)?;
    Ok(PaymentDto::from(&updated))
}

pub fn delete_payment(state: &AppState, id: u32) -> Result<(), String> {
    state.payments.delete(id)
}

#[tauri::command]
pub fn tauri_make_payment(
    state: State<'_, AppState>,
    input: CreatePaymentDto,
) -> Result<PaymentDto, String> {
    make_payment(&state, input)
}

#[tauri::command]
pub fn tauri_list_payments(state: State<'_, AppState>) -> Result<Vec<PaymentDto>, String> {
    list_payments(&state)
}

#[tauri::command]
pub fn tauri_list_payments_by_order(
    state: State<'_, AppState>,
    order_id: u32,
) -> Result<Vec<PaymentDto>, String> {
    list_payments_by_order(&state, order_id)
}

#[tauri::command]
pub fn tauri_get_payment(
    state: State<'_, AppState>,
    id: u32,
) -> Result<Option<PaymentDto>, String> {
    get_payment(&state, id)
}

#[tauri::command]
pub fn tauri_update_payment(
    state: State<'_, AppState>,
    input: UpdatePaymentDto,
) -> Result<PaymentDto, String> {
    update_payment(&state, input)
}

#[tauri::command]
pub fn tauri_delete_payment(state: State<'_, AppState>, id: u32) -> Result<(), String> {
    delete_payment(&state, id)
}
