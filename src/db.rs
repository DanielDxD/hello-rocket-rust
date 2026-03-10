use diesel::prelude::*;
use rocket_sync_db_pools::database;
use hello_rocket::{Product, NewProduct, UpdateProduct};
use hello_rocket::schema::products;

#[database("sqlite_db")]
pub struct Db(diesel::SqliteConnection);

pub async fn list_products(db: &Db) -> QueryResult<Vec<Product>> {
    db.run(|conn| {
        products::table.load::<Product>(conn)
    }).await
}

pub async fn get_product(db: &Db, id: i32) -> QueryResult<Product> {
    db.run(move |conn| {
        products::table.find(id).first::<Product>(conn)
    }).await
}

pub async fn create_product(db: &Db, new_product: NewProduct) -> QueryResult<Product> {
    db.run(move |conn| {
        diesel::insert_into(products::table)
            .values(&new_product)
            .get_result(conn)
    }).await
}

pub async fn update_product(db: &Db, id: i32, product: UpdateProduct) -> QueryResult<Product> {
    db.run(move |conn| {
        diesel::update(products::table.find(id))
            .set(&product)
            .get_result(conn)
    }).await
}

pub async fn delete_product(db: &Db, id: i32) -> QueryResult<usize> {
    db.run(move |conn| {
        diesel::delete(products::table.find(id)).execute(conn)
    }).await
}
