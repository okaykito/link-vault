//I believe axum is kinda like Express for Rust, will check once
use axum::{
    routing::{get, post},
    Router,
    extract::State,
    Json, 
    http::StatusCode,
};

use redis::{
    Client,
    Commands,
};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
//this is the req body for when creating a short url
struct ShortenRequest {
    url: String,
    expiry_seconds: Option<u64>,
}

#[derive(Serialize)]
//response for when URL is shortened
struct ShortenResponse {
    short_code: String,
    short_url: String,
    original_url: String,
    expires_in: u64,
}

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
    let _con = redis_client.get_connection()
        .expect("Failed to get Redis connected");

    println!("Connected to Redis succesfully");

    //now creating our AppState
    let state = AppState {
        redis_client: Arc::new(redis_client),
    };

    //building our application route
    let app = Router::new()
        .route("/", get(home))
        .route("/shorten", post(shorten_url))
        .with_state(state);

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

async fn shorten_url(
    State(state): State<AppState>,
    Json(payload): Json<ShortenRequest>,
) -> Result<Json<ShortenResponse>, StatusCode> 
    {
        //gen unique short code
        let short_code = nanoid::nanoid!(7); //creates a 7 char unique ID

        let expiry = payload.expiry_seconds.unwrap_or(86400);

        //get redis cncn
        let mut con = state.redis_client
            .get_connection()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        //store url in redis with expiry
        let _: () = con
            .set_ex(&short_code, &payload.url, expiry)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        print!("Shortened URL: {} -> {}", payload.url, short_code);

        let response = ShortenResponse {
            short_code: short_code.clone(),
            short_url: format!("http://localhost:3000/{}", short_code),
            original_url: payload.url,
            expires_in: expiry,
        };

        Ok(Json(response))
}