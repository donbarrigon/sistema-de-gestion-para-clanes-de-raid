use mongodb::{Client, Database, Collection};
use std::env;
use std::sync::OnceLock;

static CLIENT: OnceLock<Client> = OnceLock::new();
static DB: OnceLock<Database> = OnceLock::new();

pub async fn init() -> mongodb::error::Result<()> {
    let uri = env::var("DB_STRING")
        .unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let db_name = env::var("DB_NAME")
        .unwrap_or_else(|_| "sample_mflix_rust".to_string());

    let client = Client::with_uri_str(&uri).await?;
    let database = client.database(&db_name);
    
    CLIENT.set(client).ok();
    DB.set(database).map_err(|_| {
        mongodb::error::Error::custom("Database already initialized")
    })?;
    
    println!("✅ Conectado a MongoDB: {}", db_name);
    Ok(())
}

pub fn dbc<T: Send + Sync>(col: &str) -> Collection<T> {
    DB.get()
        .expect("⚠️  Base de datos no inicializada. Llama a init() primero")
        .collection::<T>(col)
}