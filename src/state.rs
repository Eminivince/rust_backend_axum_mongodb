pub use anyhow::Result;
pub use mongodb::{Client, Collection, Database, options::ClientOptions};

use dotenvy::dotenv;
use std::sync::Arc;

use crate::models::{note::Note, user::User};
pub struct AppState {
    pub db: Database,
    pub users: Collection<User>,
    pub notes: Collection<Note>,
}

pub async fn init_state() -> Result<Arc<AppState>> {
    dotenv().ok();

    let mongodb_uri =
        std::env::var("MONGODB_URI").unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let mut opts = ClientOptions::parse(mongodb_uri).await.unwrap();
    opts.app_name = Some("rust_note_db".to_string());

    let client = Client::with_options(opts).unwrap();

    let db_name = std::env::var("DB_NAME").unwrap_or_else(|_| "rust_note_db".to_string());
    let user_coll_name =
        std::env::var("USER_COLL_NAME").unwrap_or_else(|_| "user_coll".to_string());
    let coll_name = std::env::var("COLLECTION_NAME").unwrap_or_else(|_| "note".to_string());

    let db = client.database(&db_name);
    let users = db.collection::<User>(&user_coll_name);
    let notes = db.collection::<Note>(&coll_name);

    Ok(Arc::new(AppState { db, users, notes }))
}
