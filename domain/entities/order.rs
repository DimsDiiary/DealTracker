use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: u32,
    pub client_id: u32,
    pub service: String,
    pub description: String,
    pub total_amount: u64,
    pub status: bool,
    pub created_at: DateTime<Utc>,
    pub due_date: DateTime<Utc>,
}

impl Order {
    pub fn new(
        id: u32,
        client_id: u32,
        service: String,
        description: String,
        total_amount: u64,
        status: bool,
        created_at: DateTime<Utc>,
        due_date: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            client_id,
            service,
            description,
            total_amount,
            status,
            created_at,
            due_date,
        }
    }
}
