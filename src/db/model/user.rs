use serde::{Serialize, Deserialize};
use chrono::Utc;
use std::collections::HashSet;
use std::collections::HashMap;
use mongodb::{
    bson::doc,
    bson::oid::ObjectId,
};

use crate::db::connection::mongo::dbc;

// use crate::db::connection::mongo::dbc;

#[derive(Debug, Serialize, Deserialize)]
pub struct UserProfile {
    pub avatar: String,
    pub banner: String,
    pub name: String,
    pub nickname: String,
    pub phone: String,
    pub discord: String,
    pub city_id: Option<ObjectId>,
    pub preferences: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub email: String,
    // #[serde(skip_serializing)]
    pub password: String,
    pub profile: UserProfile,
    pub roles: HashSet<String>,
    pub permissions: HashSet<String>,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
    #[serde(default)]
    pub deleted_at: Option<chrono::DateTime<Utc>>,
}

impl User {
    pub fn new() -> Self {
        Self {
            id: None,
            email: String::new(),
            password: String::new(),
            profile: UserProfile {
                avatar: String::new(),
                banner: String::new(),
                name: String::new(),
                nickname: String::new(),
                phone: String::new(),
                discord: String::new(),
                city_id: None,
                preferences: HashMap::new(),
            },
            roles: HashSet::new(),
            permissions: HashSet::new(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
        }
    }

    pub fn can(&self, permission: &str) -> bool {
        self.permissions.contains(permission)
    }

    pub fn has_role(&self, role: &str) -> bool {
        self.roles.contains(role)
    }

    pub async fn get_all() -> mongodb::error::Result<Vec<User>> {
        let col = dbc::<User>("users");
        
        let mut cursor = col.find(doc! {}).await?;
        let mut users = Vec::new();
        
        use futures::stream::TryStreamExt;
        
        while let Some(user) = cursor.try_next().await? {
            users.push(user);
        }
        
        Ok(users)
    }

    pub async fn get_all2() -> mongodb::error::Result<Vec<User>> {
        use futures::stream::TryStreamExt;
        
        let col = dbc::<User>("users");
        let cursor = col.find(doc! {}).await?;
        
        cursor.try_collect().await
    }

    pub async fn create(mut self) -> mongodb::error::Result<User> {
        let col = dbc::<User>("users");
        
        self.created_at = Utc::now();
        self.updated_at = Utc::now();
        
        let result = col.insert_one(&self).await?;
        
        self.id = result.inserted_id.as_object_id();
        
        Ok(self)
    }

}

// ================================================================
// DTO
// ================================================================

#[derive(Debug, Deserialize)]
pub struct CreateUserDto {
    pub email: String,
    pub password: String,
    pub profile: UserProfileDto,
}

#[derive(Debug, Deserialize)]
pub struct UserProfileDto {
    pub avatar: Option<String>,
    pub banner: Option<String>,
    pub name: String,
    pub nickname: String,
    pub phone: Option<String>,
    pub discord: Option<String>,
    pub city_id: Option<ObjectId>,
}

impl From<CreateUserDto> for User {
    fn from(dto: CreateUserDto) -> Self {
        User {
            id: None,
            email: dto.email,
            password: dto.password, // ⚠️ Recuerda hashear la contraseña!
            profile: UserProfile {
                avatar: dto.profile.avatar.unwrap_or_default(),
                banner: dto.profile.banner.unwrap_or_default(),
                name: dto.profile.name,
                nickname: dto.profile.nickname,
                phone: dto.profile.phone.unwrap_or_default(),
                discord: dto.profile.discord.unwrap_or_default(),
                city_id: dto.profile.city_id,
                preferences: HashMap::new(),
            },
            roles: HashSet::new(),
            permissions: HashSet::new(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
        }
    }
}