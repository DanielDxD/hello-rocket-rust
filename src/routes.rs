use rocket::serde::json::Json;
use rocket::http::Status;
use hello_rocket::{Product, NewProduct, UpdateProduct};
use crate::db::{self, Db};

#[get("/products")]
pub async fn list(db: Db) -> Result<Json<Vec<Product>>, Status> {
    db::list_products(&db).await
        .map(Json)
        .map_err(|_| Status::InternalServerError)
}

#[get("/products/<id>")]
pub async fn get(db: Db, id: i32) -> Result<Json<Product>, Status> {
    db::get_product(&db, id).await
        .map(Json)
        .map_err(|e| {
            match e {
                diesel::result::Error::NotFound => Status::NotFound,
                _ => Status::InternalServerError,
            }
        })
}

#[post("/products", data = "<product>")]
pub async fn create(db: Db, product: Json<NewProduct>) -> Result<Json<Product>, Status> {
    db::create_product(&db, product.into_inner()).await
        .map(Json)
        .map_err(|_| Status::InternalServerError)
}

#[patch("/products/<id>", data = "<product>")]
pub async fn update(db: Db, id: i32, product: Json<UpdateProduct>) -> Result<Json<Product>, Status> {
    db::update_product(&db, id, product.into_inner()).await
        .map(Json)
        .map_err(|e| {
            match e {
                diesel::result::Error::NotFound => Status::NotFound,
                _ => Status::InternalServerError,
            }
        })
}

#[delete("/products/<id>")]
pub async fn delete(db: Db, id: i32) -> Result<Status, Status> {
    db::delete_product(&db, id).await
        .map(|rows| {
            if rows > 0 {
                Status::NoContent
            } else {
                Status::NotFound
            }
        })
        .map_err(|_| Status::InternalServerError)
}
