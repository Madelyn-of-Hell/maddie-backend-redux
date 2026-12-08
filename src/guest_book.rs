use std::fs;

use rocket::FromForm;
use serde::{Deserialize, Serialize};
use serde_cbor::to_vec;

#[derive(Serialize, Deserialize, Default)]
pub struct GuestBook(pub Vec<GuestSignature>);
impl GuestBook {
    pub fn add_message(&mut self, message: GuestSignature) {
        self.0.push(message);
    }
}

#[derive(Serialize, Deserialize, FromForm)]
pub struct GuestSignature {
    pub author: String,
    pub message: String,
}

pub const GUEST_BOOK_FILENAME: &str = "guest_book.dat";
pub fn create_guest_book_if_not_exists() {
    if let Ok(true) = fs::exists(GUEST_BOOK_FILENAME) {
        return;
    }
    let guest_book = GuestBook::default();

    fs::write(
        GUEST_BOOK_FILENAME,
        to_vec(&guest_book).expect("Couldn't serialise guest book"),
    )
    .expect("Couldn't create guest book!");
}
