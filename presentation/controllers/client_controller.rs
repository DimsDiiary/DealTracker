use chrono::Utc;
use tauri::State;

use crate::application::dtos::client_dto::{ClientDto, CreateClientDto, UpdateClientDto};
use crate::domain::entities::client::Client;
use crate::infrastructure::services::app_state::AppState;
use crate::presentation::controllers::{require_non_empty, resolve_next_id};

pub fn create_client(state: &AppState, input: CreateClientDto) -> Result<ClientDto, String> {
    require_non_empty(&input.name, "Client name")?;
    require_non_empty(&input.email, "Client email")?;

    let existing = state.clients.find_all()?;
    let id = resolve_next_id(input.id, existing.iter().map(|c| c.id));
    let client = Client::new(
        id,
        input.name,
        input.phone,
        input.email,
        input.company,
        input.status,
        Utc::now(),
    );
    state.clients.save(&client)?;
    Ok(ClientDto::from(&client))
}

pub fn list_clients(state: &AppState) -> Result<Vec<ClientDto>, String> {
    let clients = state.clients.find_all()?;
    Ok(clients.iter().map(ClientDto::from).collect())
}

pub fn get_client(state: &AppState, id: u32) -> Result<Option<ClientDto>, String> {
    let client = state.clients.find_by_id(id)?;
    Ok(client.as_ref().map(ClientDto::from))
}

pub fn update_client(state: &AppState, input: UpdateClientDto) -> Result<ClientDto, String> {
    require_non_empty(&input.name, "Client name")?;
    require_non_empty(&input.email, "Client email")?;

    let existing = state
        .clients
        .find_by_id(input.id)?
        .ok_or_else(|| format!("Client with id {} not found", input.id))?;

    let updated = Client::new(
        input.id,
        input.name,
        input.phone,
        input.email,
        input.company,
        input.status,
        existing.created_at,
    );
    state.clients.update(&updated)?;
    Ok(ClientDto::from(&updated))
}

pub fn delete_client(state: &AppState, id: u32) -> Result<(), String> {
    state.clients.delete(id)
}

#[tauri::command]
pub fn tauri_create_client(
    state: State<'_, AppState>,
    input: CreateClientDto,
) -> Result<ClientDto, String> {
    create_client(&state, input)
}

#[tauri::command]
pub fn tauri_list_clients(state: State<'_, AppState>) -> Result<Vec<ClientDto>, String> {
    list_clients(&state)
}

#[tauri::command]
pub fn tauri_get_client(
    state: State<'_, AppState>,
    id: u32,
) -> Result<Option<ClientDto>, String> {
    get_client(&state, id)
}

#[tauri::command]
pub fn tauri_update_client(
    state: State<'_, AppState>,
    input: UpdateClientDto,
) -> Result<ClientDto, String> {
    update_client(&state, input)
}

#[tauri::command]
pub fn tauri_delete_client(state: State<'_, AppState>, id: u32) -> Result<(), String> {
    delete_client(&state, id)
}
