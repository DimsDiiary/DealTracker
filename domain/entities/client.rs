use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Client {
    pub id: u32,
    pub name: String,
    pub phone: String,
    pub email: String,
    pub company: String,
    pub status: bool,
    pub created_at: DateTime<Utc>,
}

impl Client {
    pub fn new(
        id: u32,
        name: String,
        phone: String,
        email: String,
        company: String,
        status: bool,
        created_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            name,
            phone,
            email,
            company,
            status,
            created_at,
        }
    }
}
