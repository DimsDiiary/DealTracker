pub mod controllers;

use tauri::Manager;

use crate::infrastructure::config::database_config::DatabaseConfig;
use crate::infrastructure::services::app_state::AppState;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let db_dir = app
                .path()
                .app_local_data_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("."));
            let config = DatabaseConfig::new(db_dir.join("deal_tracker.db"));
            let state = AppState::from_sqlite_config(&config)
                .map_err(|err| std::io::Error::new(std::io::ErrorKind::Other, err))?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            controllers::client_controller::tauri_create_client,
            controllers::client_controller::tauri_list_clients,
            controllers::client_controller::tauri_get_client,
            controllers::client_controller::tauri_update_client,
            controllers::client_controller::tauri_delete_client,
            controllers::order_controller::tauri_create_order,
            controllers::order_controller::tauri_list_orders,
            controllers::order_controller::tauri_list_orders_by_client,
            controllers::order_controller::tauri_get_order,
            controllers::order_controller::tauri_update_order,
            controllers::order_controller::tauri_delete_order,
            controllers::payment_controller::tauri_make_payment,
            controllers::payment_controller::tauri_list_payments,
            controllers::payment_controller::tauri_list_payments_by_order,
            controllers::payment_controller::tauri_get_payment,
            controllers::payment_controller::tauri_update_payment,
            controllers::payment_controller::tauri_delete_payment,
            controllers::activity_controller::tauri_create_activity,
            controllers::activity_controller::tauri_list_activities,
            controllers::activity_controller::tauri_list_activities_by_client,
            controllers::activity_controller::tauri_get_activity,
            controllers::activity_controller::tauri_update_activity,
            controllers::activity_controller::tauri_delete_activity,
        ])
        .run(tauri::generate_context!())
        .expect("error while running DealTracker Tauri application");
}
