use std::sync::Arc;

use crate::domain::repositories::activity_repository::ActivityRepository;
use crate::domain::repositories::client_repository::ClientRepository;
use crate::domain::repositories::order_repository::OrderRepository;
use crate::domain::repositories::payment_repository::PaymentRepository;
use crate::infrastructure::config::database_config::DatabaseConfig;
use crate::infrastructure::persistence::sqlite_activity_repository::SqliteActivityRepository;
use crate::infrastructure::persistence::sqlite_client_repository::SqliteClientRepository;
use crate::infrastructure::persistence::sqlite_connection::open_sqlite_connection;
use crate::infrastructure::persistence::sqlite_order_repository::SqliteOrderRepository;
use crate::infrastructure::persistence::sqlite_payment_repository::SqlitePaymentRepository;

#[derive(Clone)]
pub struct AppState {
    pub clients: Arc<dyn ClientRepository + Send + Sync>,
    pub orders: Arc<dyn OrderRepository + Send + Sync>,
    pub payments: Arc<dyn PaymentRepository + Send + Sync>,
    pub activities: Arc<dyn ActivityRepository + Send + Sync>,
}

impl AppState {
    pub fn from_sqlite_config(config: &DatabaseConfig) -> Result<Self, String> {
        let conn = open_sqlite_connection(config)?;
        Ok(Self {
            clients: Arc::new(SqliteClientRepository::new(conn.clone())),
            orders: Arc::new(SqliteOrderRepository::new(conn.clone())),
            payments: Arc::new(SqlitePaymentRepository::new(conn.clone())),
            activities: Arc::new(SqliteActivityRepository::new(conn)),
        })
    }
}
