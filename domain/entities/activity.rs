use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    pub id: u32,
    pub client_id: u32,
    pub activity_type: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
}

impl Activity {
    pub fn make(
        id: u32,
        client_id: u32,
        activity_type: String,
        description: String,
        created_at: DateTime<Utc>,
    ) -> Result<Self, String> {
        if activity_type.trim().is_empty() {
            return Err(String::from("Activity type cannot be empty"));
        }
        if description.trim().is_empty() {
            return Err(String::from("Activity description cannot be empty"));
        }

        Ok(Self {
            id,
            client_id,
            activity_type,
            description,
            created_at,
        })
    }
}
