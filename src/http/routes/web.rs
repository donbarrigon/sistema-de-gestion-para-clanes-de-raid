
use actix_web::{web};
use crate::http::controller::user;
// === Módulos de rutas ===

pub fn all_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(user::store)
        .service(user::index);
}