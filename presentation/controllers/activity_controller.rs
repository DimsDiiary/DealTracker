use chrono::Utc;
use tauri::State;

use crate::application::dtos::activity_dto::{ActivityDto, CreateActivityDto, UpdateActivityDto};
use crate::domain::entities::activity::Activity;
use crate::infrastructure::services::app_state::AppState;
use crate::presentation::controllers::resolve_next_id;

pub fn create_activity(state: &AppState, input: CreateActivityDto) -> Result<ActivityDto, String> {
    if state.clients.find_by_id(input.client_id)?.is_none() {
        return Err(format!("Client with id {} not found", input.client_id));
    }

    let existing = state.activities.find_all()?;
    let id = resolve_next_id(input.id, existing.iter().map(|a| a.id));
    let activity = Activity::make(
        id,
        input.client_id,
        input.activity_type,
        input.description,
        Utc::now(),
    )?;
    state.activities.save(&activity)?;
    Ok(ActivityDto::from(&activity))
}

pub fn list_activities(state: &AppState) -> Result<Vec<ActivityDto>, String> {
    let activities = state.activities.find_all()?;
    Ok(activities.iter().map(ActivityDto::from).collect())
}

pub fn list_activities_by_client(
    state: &AppState,
    client_id: u32,
) -> Result<Vec<ActivityDto>, String> {
    let activities = state.activities.find_by_client_id(client_id)?;
    Ok(activities.iter().map(ActivityDto::from).collect())
}

pub fn get_activity(state: &AppState, id: u32) -> Result<Option<ActivityDto>, String> {
    let activity = state.activities.find_by_id(id)?;
    Ok(activity.as_ref().map(ActivityDto::from))
}

pub fn update_activity(state: &AppState, input: UpdateActivityDto) -> Result<ActivityDto, String> {
    if state.clients.find_by_id(input.client_id)?.is_none() {
        return Err(format!("Client with id {} not found", input.client_id));
    }

    let existing = state
        .activities
        .find_by_id(input.id)?
        .ok_or_else(|| format!("Activity with id {} not found", input.id))?;

    let updated = Activity::make(
        input.id,
        input.client_id,
        input.activity_type,
        input.description,
        existing.created_at,
    )?;
    state.activities.update(&updated)?;
    Ok(ActivityDto::from(&updated))
}

pub fn delete_activity(state: &AppState, id: u32) -> Result<(), String> {
    state.activities.delete(id)
}

#[tauri::command]
pub fn tauri_create_activity(
    state: State<'_, AppState>,
    input: CreateActivityDto,
) -> Result<ActivityDto, String> {
    create_activity(&state, input)
}

#[tauri::command]
pub fn tauri_list_activities(state: State<'_, AppState>) -> Result<Vec<ActivityDto>, String> {
    list_activities(&state)
}

#[tauri::command]
pub fn tauri_list_activities_by_client(
    state: State<'_, AppState>,
    client_id: u32,
) -> Result<Vec<ActivityDto>, String> {
    list_activities_by_client(&state, client_id)
}

#[tauri::command]
pub fn tauri_get_activity(
    state: State<'_, AppState>,
    id: u32,
) -> Result<Option<ActivityDto>, String> {
    get_activity(&state, id)
}

#[tauri::command]
pub fn tauri_update_activity(
    state: State<'_, AppState>,
    input: UpdateActivityDto,
) -> Result<ActivityDto, String> {
    update_activity(&state, input)
}

#[tauri::command]
pub fn tauri_delete_activity(state: State<'_, AppState>, id: u32) -> Result<(), String> {
    delete_activity(&state, id)
}
