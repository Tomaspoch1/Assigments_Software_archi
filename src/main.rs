#[macro_use] extern crate rocket;
#[macro_use] extern crate diesel;

use rocket_sync_db_pools::database;

#[database("sqlite_db")]
pub struct DbConn(diesel::SqliteConnection);

#[get("/")]
async fn index(conn: DbConn) -> &'static str {
    // podrías hacer cosas con la DB usando `conn.run(...)`
    "Conectado a la DB con Rocket + SQLite!"
}

#[launch]
fn rocket() -> _ {
    rocket::build()
        .attach(DbConn::fairing())
        .mount("/", routes![index])
}
