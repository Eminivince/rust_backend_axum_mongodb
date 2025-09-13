use std::result::Result::Ok;
use anyhow::Result;

mod models;
mod routes;
mod state;
mod handlers;

use crate::routes::app_router;
use crate::state::init_state;

#[tokio::main]
async fn main() -> Result<()> {
    let state = init_state().await?;
    // build our application with a single route
    let app = app_router(state);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
    Ok(())
}
