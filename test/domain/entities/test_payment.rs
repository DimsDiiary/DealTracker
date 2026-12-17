use chrono::Utc;

use crate::domain::entities::payment::Payment;

#[test]
fn should_make_payment() {
    let id = 1;
    let order_id = 1;
    let amount = 1000;
    let payment_method = String::from("visa");
    let payment_at = Utc::now();
    let reference = String::from("12Fn43");

    let payment = Payment::make(
        id,
        order_id,
        amount,
        payment_method.clone(),
        payment_at,
        reference.clone(),
    )
    .expect("a valid payment should be created");

    assert_eq!(payment.id, id);
    assert_eq!(payment.order_id, order_id);
    assert_eq!(payment.amount, amount);
    assert_eq!(payment.payment_method, payment_method);
    assert_eq!(payment.payment_at, payment_at);
    assert_eq!(payment.reference, reference);
}
