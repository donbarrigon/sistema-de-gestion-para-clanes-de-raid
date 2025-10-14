use actix_web::{get, post, web::Json, Result, HttpResponse};
use serde_json::json;
use crate::db::model::user::{User, CreateUserDto};

#[get("/api/users")]
pub async fn index() -> Result<HttpResponse> {
    match User::get_all().await {
        Ok(users) => Ok(HttpResponse::Ok().json(users)),
        Err(e) => {
            eprintln!("Error al obtener usuarios: {:?}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": e.to_string(),
                "message": "Error al obtener usuarios"
            })))
        }
    }
}

#[post("/api/users")]
pub async fn store(user_dto: Json<CreateUserDto>) -> Result<HttpResponse> {
    // Convertir DTO a User
    let user: User = user_dto.into_inner().into();
    
    // Insertar en la base de datos
    match user.create().await {
        Ok(inserted_user) => {
            Ok(HttpResponse::Created().json(json! ({
                "success": true,
                "message": "Usuario creado exitosamente",
                "data": inserted_user
            })))
        }
        Err(e) => {
            eprintln!("❌ Error al crear usuario: {:?}", e);
            
            // Manejar error de email duplicado
            if e.to_string().contains("duplicate key") {
                return Ok(HttpResponse::Conflict().json(json!({
                    "success": false,
                    "error": "El email ya está registrado"
                })));
            }
            
            Ok(HttpResponse::InternalServerError().json(json!({
                "success": false,
                "error": "Error al crear el usuario"
            })))
        }
    }
}