use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::entities::payment::Payment;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentDto {
    pub id: u32,
    pub order_id: u32,
    pub amount: u64,
    pub payment_method: String,
    pub payment_at: DateTime<Utc>,
    pub reference: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreatePaymentDto {
    pub id: Option<u32>,
    pub order_id: u32,
    pub amount: u64,
    pub payment_method: String,
    pub reference: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdatePaymentDto {
    pub id: u32,
    pub order_id: u32,
    pub amount: u64,
    pub payment_method: String,
    pub reference: String,
}

impl From<&Payment> for PaymentDto {
    fn from(payment: &Payment) -> Self {
        Self {
            id: payment.id,
            order_id: payment.order_id,
            amount: payment.amount,
            payment_method: payment.payment_method.clone(),
            payment_at: payment.payment_at,
            reference: payment.reference.clone(),
        }
    }
}
