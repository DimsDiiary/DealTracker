use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::entities::client::Client;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientDto {
    pub id: u32,
    pub name: String,
    pub phone: String,
    pub email: String,
    pub company: String,
    pub status: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateClientDto {
    pub id: Option<u32>,
    pub name: String,
    pub phone: String,
    pub email: String,
    pub company: String,
    pub status: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateClientDto {
    pub id: u32,
    pub name: String,
    pub phone: String,
    pub email: String,
    pub company: String,
    pub status: bool,
}

impl From<&Client> for ClientDto {
    fn from(client: &Client) -> Self {
        Self {
            id: client.id,
            name: client.name.clone(),
            phone: client.phone.clone(),
            email: client.email.clone(),
            company: client.company.clone(),
            status: client.status,
            created_at: client.created_at,
        }
    }
}
