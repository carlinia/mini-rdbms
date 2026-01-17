mod lib_types;
mod parser;
mod engine;

use axum::{
    routing::post,
    Router, Json, extract::State,
};
use std::sync::{Arc, Mutex};
use serde::{Deserialize, Serialize};

// Shared state
struct AppState {
    db: Mutex<engine::Database>,
}

#[tokio::main]
async fn main() {
    let shared_state = Arc::new(AppState {
        db: Mutex::new(engine::Database::new()),
    });

    let app = Router::new()
        .route("/query", post(handle_query))
        .with_state(shared_state);

    println!("Mini RDBMS running on http://0.0.0.0:8080");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[derive(Deserialize)]
struct QueryRequest {
    query: String,
}

#[derive(Serialize)]
struct QueryResponse {
    result: String,
    error: Option<String>,
}

async fn handle_query(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<QueryRequest>,
) -> Json<QueryResponse> {
    println!("Received query: {}", payload.query);
    
    // Parse
    let cmd = match parser::parse(&payload.query) {
        Ok(c) => c,
        Err(e) => return Json(QueryResponse { result: "".to_string(), error: Some(e) }),
    };
    
    // Execute
    let mut db = state.db.lock().unwrap();
    match db.execute(cmd) {
        Ok(res) => Json(QueryResponse { result: res, error: None }),
        Err(e) => Json(QueryResponse { result: "".to_string(), error: Some(e) }),
    }
}
