mod generator;
mod guest_book;

use generator::{compile_facade, compile_real_site};
use rocket::{
    Request,
    form::Form,
    get,
    http::{ContentType, Status},
    post,
    request::{FromRequest, Outcome},
    response::content::RawHtml,
    routes,
};
use serde_json::{from_slice, to_vec};
use std::{fs, path::PathBuf};

use crate::guest_book::{
    GUEST_BOOK_FILENAME, GuestBook, GuestSignature, create_guest_book_if_not_exists,
};

#[rocket::launch]
fn launch() -> _ {
    fs::write("facade.html", compile_facade()).unwrap();
    fs::write("real.html", compile_real_site()).unwrap();
    create_guest_book_if_not_exists();
    rocket::build().mount(
        "/",
        routes![real_site, facade, serve_content, add_guest_message],
    )
}

#[get("/")]
fn real_site(_cookie_guard: CookieGuard) -> Result<RawHtml<String>, Status> {
    let site_read = fs::read_to_string("real.html");

    if let Ok(site) = site_read {
        Ok(RawHtml(site))
    } else {
        Err(Status::InternalServerError)
    }
}

#[get("/", rank = 2)]
fn facade() -> Result<RawHtml<String>, Status> {
    let facade_read = fs::read_to_string("facade.html");

    if let Ok(facade) = facade_read {
        Ok(RawHtml(facade))
    } else {
        Err(Status::InternalServerError)
    }
}

#[post("/guest_book", data = "<guest_signature>")]
fn add_guest_message(guest_signature: Form<GuestSignature>) -> Status {
    let Ok(guest_book_bytes) = fs::read(GUEST_BOOK_FILENAME) else {
        return Status::InternalServerError;
    };
    let Ok(mut guest_book) = from_slice::<GuestBook>(&guest_book_bytes) else {
        return Status::InternalServerError;
    };

    guest_book.add_message(guest_signature.into_inner());

    if !to_vec(&guest_book)
        .ok()
        .and_then(|guest_book_bytes| fs::write(GUEST_BOOK_FILENAME, guest_book_bytes).ok())
        .is_some()
    {
        return Status::InternalServerError;
    }

    if fs::write("facade.html", compile_facade())
        .and(fs::write("real.html", compile_real_site()))
        .is_ok()
    {
        Status::Ok
    } else {
        Status::InternalServerError
    }
}

#[get("/<file..>", rank = 3)]
fn serve_content(file: PathBuf) -> Result<(ContentType, Vec<u8>), Status> {
    const SERVABLE_FILES: [&str; 8] = [
        "main.css",
        "main.js",
        "files/88x31.gif",
        "files/percy_button.gif",
        "files/Faceplate Round.png",
        "files/Normal Round.png",
        "files/Jetbrains Mono.woff2",
        "files/robots.txt",
    ];
    let file = file.to_string_lossy().to_string();
    if SERVABLE_FILES.contains(&file.as_str()) {
        (match file.as_str() {
            "main.css" => fs::read("main.css").map(|data| (ContentType::CSS, data)),
            "main.js" => fs::read("main.js").map(|data| (ContentType::JavaScript, data)),
            "files/88x31.gif" => fs::read("files/88x31.gif").map(|data| (ContentType::GIF, data)),
            "files/percy_button.gif" => {
                fs::read("files/percy_button.gif").map(|data| (ContentType::GIF, data))
            }
            "files/Faceplate Round.png" => {
                fs::read("files/Faceplate Round.png").map(|data| (ContentType::PNG, data))
            }
            "files/Normal Round.png" => {
                fs::read("files/Normal Round.png").map(|data| (ContentType::PNG, data))
            }
            "files/Jetbrains Mono.woff2" => {
                fs::read("files/Jetbrains Mono.woff2").map(|data| (ContentType::WOFF2, data))
            }
            "files/robots.txt" => {
                fs::read("files/robots.txt").map(|data| (ContentType::Text, data))
            }
            _ => std::io::Result::Err(std::io::Error::new(std::io::ErrorKind::NotFound, "Nope")),
        })
        .map_err(|_| Status::InternalServerError)
    } else {
        println!("{file}");
        Err(Status::NotFound)
    }
}

struct CookieGuard();

#[rocket::async_trait]
impl<'r> FromRequest<'r> for CookieGuard {
    type Error = ();

    async fn from_request(req: &'r Request<'_>) -> Outcome<Self, Self::Error> {
        if let Some(cookie) = dbg!(req.cookies().get("those who know"))
            && cookie.value() == "meee :3"
        {
            Outcome::Success(CookieGuard())
        } else {
            Outcome::Forward(Status::Unauthorized)
        }
    }
}
