//I believe axum is kinda like Express for Rust, will check once
use axum::{
    Json, Router, extract::{Path, State}, http::StatusCode, response::Redirect, routing::{get, post}, response::Html,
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
        .route("/", get(serve_html))
        .route("/shorten", post(shorten_url))
        .route("/:short_code", get(redirect_url))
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

        println!("Shortened URL: {} -> {}", payload.url, short_code);

        let response = ShortenResponse {
            short_code: short_code.clone(),
            short_url: format!("http://localhost:3000/{}", short_code),
            original_url: payload.url,
            expires_in: expiry,
        };

        Ok(Json(response))
}

async fn redirect_url(
    State(state): State<AppState>,
    Path(short_code): Path<String>,
) -> Result<Redirect, StatusCode> 
    { 
        let mut con = state.redis_client
            .get_connection()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        let original_url: Option<String> = con
            .get(&short_code)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            
        match original_url {
            Some(url) => {
                println!("Redirecting {} -> {}", short_code, url);
                Ok(Redirect::permanent(&url))
            }

            None => {
                println!("Short code not found: {} ", short_code);
                Err(StatusCode::NOT_FOUND)
            }
        }
}



async fn serve_html() -> Html<&'static str> {
    Html(r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Link-Vault - URL Shortener</title>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            min-height: 100vh;
            display: flex;
            justify-content: center;
            align-items: center;
            padding: 20px;
        }
        .container {
            background: white;
            padding: 40px;
            border-radius: 20px;
            box-shadow: 0 20px 60px rgba(0,0,0,0.3);
            max-width: 500px;
            width: 100%;
        }
        h1 {
            color: #667eea;
            margin-bottom: 30px;
            text-align: center;
        }
        input, button {
            width: 100%;
            padding: 15px;
            margin-bottom: 15px;
            border: 2px solid #e0e0e0;
            border-radius: 10px;
            font-size: 16px;
        }
        input:focus {
            outline: none;
            border-color: #667eea;
        }
        button {
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            border: none;
            cursor: pointer;
            font-weight: bold;
            transition: transform 0.2s;
        }
        button:hover {
            transform: translateY(-2px);
        }
        #result {
            margin-top: 20px;
            padding: 20px;
            background: #f5f5f5;
            border-radius: 10px;
            display: none;
        }
        #result.show {
            display: block;
        }
        .short-url {
            color: #667eea;
            font-weight: bold;
            word-break: break-all;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>🔗 Link-Vault</h1>
        <input type="url" id="urlInput" placeholder="Enter your long URL here..." required>
        <input type="number" id="expiryInput" placeholder="Expiry in seconds (default: 86400)" min="60">
        <button onclick="shortenUrl()">Shorten URL</button>
        
        <div id="result">
            <p>Your short URL:</p>
            <p class="short-url" id="shortUrl"></p>
            <p style="margin-top: 10px; font-size: 14px; color: #666;">
                Expires in <span id="expiry"></span> seconds
            </p>
        </div>
    </div>

    <script>
        async function shortenUrl() {
            const url = document.getElementById('urlInput').value;
            const expiry = document.getElementById('expiryInput').value;
            
            if (!url) {
                alert('Please enter a URL');
                return;
            }

            const payload = { url };
            if (expiry) {
                payload.expiry_seconds = parseInt(expiry);
            }

            try {
                const response = await fetch('/shorten', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify(payload)
                });

                const data = await response.json();
                
                document.getElementById('shortUrl').textContent = data.short_url;
                document.getElementById('expiry').textContent = data.expires_in;
                document.getElementById('result').classList.add('show');
            } catch (error) {
                alert('Error shortening URL: ' + error);
            }
        }
    </script>
</body>
</html>
    "#)
}