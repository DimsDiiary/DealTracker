use chrono::Utc;

use crate::domain::entities::client::Client;

#[test]
fn should_create_client() {
    let id = 1;
    let name = String::from("Bob");
    // Changed from `u32` (a type) to a `String` value so the leading `0` is preserved.
    let phone = String::from("0332455");
    let email = String::from("Bob@gmail.com");
    let company = String::from("Donera");
    // Changed from `bolean` (misspelled type) to the boolean value `true`.
    let status = true;
    // Added `;` and called `Utc::now()` to get an actual `DateTime<Utc>` value.
    let created_at = Utc::now();

    // Fixed `cleint` -> `client` and `Client:new` -> `Client::new`.
    let client = Client::new(id, name, phone, email, company, status, created_at);

    assert_eq!(client.id, 1);
    assert_eq!(client.name, "Bob");
    assert_eq!(client.phone, "0332455");
    // Fixed `"Boil@gmail.com"` -> `"Bob@gmail.com"` to match the input above.
    assert_eq!(client.email, "Bob@gmail.com");
    assert_eq!(client.company, "Donera");
    assert_eq!(client.status, true);
    // Compare against the `created_at` value instead of the `Utc` type.
    assert_eq!(client.created_at, created_at);
}
