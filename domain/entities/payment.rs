use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payment {
    pub id: u32,
    pub order_id: u32,
    pub amount: u64,
    pub payment_method: String,
    pub payment_at: DateTime<Utc>,
    pub reference: String,
}

impl Payment {
    pub fn make(
        id: u32,
        order_id: u32,
        amount: u64,
        payment_method: String,
        payment_at: DateTime<Utc>,
        reference: String,
    ) -> Result<Self, String> {
        if amount == 0 {
            return Err(String::from("Payment amount must be greater than zero"));
        }
        if payment_method.trim().is_empty() {
            return Err(String::from("Payment method cannot be empty"));
        }
        if reference.trim().is_empty() {
            return Err(String::from("Payment reference cannot be empty"));
        }

        Ok(Self {
            id,
            order_id,
            amount,
            payment_method,
            payment_at,
            reference,
        })
    }
}
