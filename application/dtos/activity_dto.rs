use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::entities::activity::Activity;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityDto {
    pub id: u32,
    pub client_id: u32,
    pub activity_type: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateActivityDto {
    pub id: Option<u32>,
    pub client_id: u32,
    pub activity_type: String,
    pub description: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateActivityDto {
    pub id: u32,
    pub client_id: u32,
    pub activity_type: String,
    pub description: String,
}

impl From<&Activity> for ActivityDto {
    fn from(activity: &Activity) -> Self {
        Self {
            id: activity.id,
            client_id: activity.client_id,
            activity_type: activity.activity_type.clone(),
            description: activity.description.clone(),
            created_at: activity.created_at,
        }
    }
}
