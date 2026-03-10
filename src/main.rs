#[macro_use]
extern crate rocket;

mod db;
mod routes;

use db::Db;
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};
use rocket::fairing::AdHoc;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

async fn run_migrations(rocket: rocket::Rocket<rocket::Build>) -> rocket::Rocket<rocket::Build> {
    println!(">>> Starting database diagnostic...");
    println!(">>> Current directory: {:?}", std::env::current_dir().unwrap());
    
    let db_url = rocket.figment().extract_inner::<String>("databases.sqlite_db.url");
    println!(">>> Configured database URL: {:?}", db_url);

    match Db::get_one(&rocket).await {
        Some(db) => {
            println!(">>> Connection pool initialized. Running migrations...");
            db.run(|conn| {
                match conn.run_pending_migrations(MIGRATIONS) {
                    Ok(_) => println!(">>> Migrations completed successfully."),
                    Err(e) => println!(">>> Migration error: {:?}", e),
                }
            }).await;
        },
        None => {
            println!(">>> ERROR: Failed to get database connection from pool!");
        }
    }
    rocket
}

#[launch]
fn rocket() -> _ {
    rocket::build()
        .attach(Db::fairing())
        .attach(AdHoc::on_ignite("Diesel Migrations", run_migrations))
        .mount(
            "/",
            routes![
                routes::list,
                routes::get,
                routes::create,
                routes::update,
                routes::delete,
            ],
        )
}
