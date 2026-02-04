//I believe axum is kinda like Express for Rust, will check once
use axum::{
    routing::{get, post},
    Router,
    extract::State,
};

use redis::Client;
use std::sync::Arc;

//dk what derive is neither what clone is
#[derive(Clone)]
//struct is kinda like um in java constructor mein define krte they waise hi idhr isse karte hein i believe
struct AppState {
    redis_client: Arc<Client>,
}


//our async runtime? ive to google that once we are done to knw more
#[tokio::main]
async fn main() {

    //we connect to Redis now
    let redis_client = Client::open("redis://127.0.0.1:6379")
        .expect("failed to connect to Redis");

    //test the connection?
    let mut con = redis_client.get_connection()
        .expect("Failed to get Redis connected");

    println!("Connected to Redis succesfully");

    //now creating our AppState
    let state = AppState {
        redis_client: Arc::new(redis_client),
    };

    //building our application route
    let app = Router::new()
        .route("/", get(|| async {"Hello from Link-Vault!"}));

    //running server on lh:3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("Server running on localhost:3000");

    axum::serve(listener,app).await.unwrap();

    }

//our home route handler> dk what that is
async fn home() -> &'static str {
    "Link Vault API is running"
}