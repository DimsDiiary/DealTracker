use chrono::{Duration, Utc};
use tauri::State;

use crate::application::dtos::order_dto::{CreateOrderDto, OrderDto, UpdateOrderDto};
use crate::domain::entities::order::Order;
use crate::infrastructure::services::app_state::AppState;
use crate::presentation::controllers::{require_non_empty, resolve_next_id};

pub fn create_order(state: &AppState, input: CreateOrderDto) -> Result<OrderDto, String> {
    require_non_empty(&input.service, "Order service")?;
    if state.clients.find_by_id(input.client_id)?.is_none() {
        return Err(format!("Client with id {} not found", input.client_id));
    }

    let now = Utc::now();
    let existing = state.orders.find_all()?;
    let id = resolve_next_id(input.id, existing.iter().map(|o| o.id));
    let due_date = input.due_date.unwrap_or_else(|| now + Duration::days(14));
    let order = Order::new(
        id,
        input.client_id,
        input.service,
        input.description,
        input.total_amount,
        input.status,
        now,
        due_date,
    );
    state.orders.save(&order)?;
    Ok(OrderDto::from(&order))
}

pub fn list_orders(state: &AppState) -> Result<Vec<OrderDto>, String> {
    let orders = state.orders.find_all()?;
    Ok(orders.iter().map(OrderDto::from).collect())
}

pub fn list_orders_by_client(state: &AppState, client_id: u32) -> Result<Vec<OrderDto>, String> {
    let orders = state.orders.find_by_client_id(client_id)?;
    Ok(orders.iter().map(OrderDto::from).collect())
}

pub fn get_order(state: &AppState, id: u32) -> Result<Option<OrderDto>, String> {
    let order = state.orders.find_by_id(id)?;
    Ok(order.as_ref().map(OrderDto::from))
}

pub fn update_order(state: &AppState, input: UpdateOrderDto) -> Result<OrderDto, String> {
    require_non_empty(&input.service, "Order service")?;
    if state.clients.find_by_id(input.client_id)?.is_none() {
        return Err(format!("Client with id {} not found", input.client_id));
    }

    let existing = state
        .orders
        .find_by_id(input.id)?
        .ok_or_else(|| format!("Order with id {} not found", input.id))?;

    let updated = Order::new(
        input.id,
        input.client_id,
        input.service,
        input.description,
        input.total_amount,
        input.status,
        existing.created_at,
        input.due_date,
    );
    state.orders.update(&updated)?;
    Ok(OrderDto::from(&updated))
}

pub fn delete_order(state: &AppState, id: u32) -> Result<(), String> {
    state.orders.delete(id)
}

#[tauri::command]
pub fn tauri_create_order(
    state: State<'_, AppState>,
    input: CreateOrderDto,
) -> Result<OrderDto, String> {
    create_order(&state, input)
}

#[tauri::command]
pub fn tauri_list_orders(state: State<'_, AppState>) -> Result<Vec<OrderDto>, String> {
    list_orders(&state)
}

#[tauri::command]
pub fn tauri_list_orders_by_client(
    state: State<'_, AppState>,
    client_id: u32,
) -> Result<Vec<OrderDto>, String> {
    list_orders_by_client(&state, client_id)
}

#[tauri::command]
pub fn tauri_get_order(state: State<'_, AppState>, id: u32) -> Result<Option<OrderDto>, String> {
    get_order(&state, id)
}

#[tauri::command]
pub fn tauri_update_order(
    state: State<'_, AppState>,
    input: UpdateOrderDto,
) -> Result<OrderDto, String> {
    update_order(&state, input)
}

#[tauri::command]
pub fn tauri_delete_order(state: State<'_, AppState>, id: u32) -> Result<(), String> {
    delete_order(&state, id)
}
