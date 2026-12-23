use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::entities::order::Order;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderDto {
    pub id: u32,
    pub client_id: u32,
    pub service: String,
    pub description: String,
    pub total_amount: u64,
    pub status: bool,
    pub created_at: DateTime<Utc>,
    pub due_date: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateOrderDto {
    pub id: Option<u32>,
    pub client_id: u32,
    pub service: String,
    pub description: String,
    pub total_amount: u64,
    pub status: bool,
    pub due_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateOrderDto {
    pub id: u32,
    pub client_id: u32,
    pub service: String,
    pub description: String,
    pub total_amount: u64,
    pub status: bool,
    pub due_date: DateTime<Utc>,
}

impl From<&Order> for OrderDto {
    fn from(order: &Order) -> Self {
        Self {
            id: order.id,
            client_id: order.client_id,
            service: order.service.clone(),
            description: order.description.clone(),
            total_amount: order.total_amount,
            status: order.status,
            created_at: order.created_at,
            due_date: order.due_date,
        }
    }
}
