use axum::{
    Json, Router, extract::{Path, State}, http::StatusCode, response::Redirect, routing::{get, post}
};
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres, postgres::PgPoolOptions, Row};
use rand::{distr::SampleString};
use rand::{distr::Alphanumeric};
use std::env;
use dotenv::dotenv;
#[tokio::main]
async fn main() {
    dotenv().ok();
    tracing_subscriber::fmt::init();

    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in .env file");
    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url).await.unwrap();



    let app = Router::new()
    .route("/{link}", get(redirect))
    .route("/shorter", post(create))
    .with_state(db);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener,app).await.unwrap();
}

async fn redirect(Path(link): Path<String>,State(data): State<Pool<Postgres>>, ) -> Result<Redirect, StatusCode> {
    let mut tx = data.begin().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    
    let row = sqlx::query("SELECT original_url FROM public.url WHERE short_code = $1")
        .bind(&link)
        .fetch_one(&mut *tx) 
        .await
        .map_err(|e| {
            eprintln!("Ошибка поиска: {:?}", e);
            StatusCode::NOT_FOUND 
        })?;

    let original_url: String = row.get("original_url");

    sqlx::query("UPDATE public.url SET visits = visits + 1 WHERE short_code = $1")
        .bind(&link)
        .execute(&mut *tx) 
        .await
        .map_err(|e| {
            eprintln!("Ошибка апдейта: {:?}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    tx.commit().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Redirect::to(&original_url))

    
}

#[derive(Deserialize, Serialize)]
struct LinkCreate {
    url: String
}
fn generate_random_string(length: usize) -> String {
    Alphanumeric.sample_string(&mut rand::rng(), length)
}

async fn create(
    State(data): State<Pool<Postgres>>, 
    Json(url): Json<LinkCreate>, 
) -> Result<Json<LinkCreate>, StatusCode> {
    let id: String = generate_random_string(5);
    let link: String = generate_random_string(5);

    let mut tx = data.begin().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    sqlx::query("INSERT INTO public.url(id, original_url, short_code, visits) VALUES ($1, $2, $3, 0)")
        .bind(&id)        
        .bind(&url.url)
        .bind(&link)
        .execute(&mut *tx)
        .await
        .map_err(|e| {
            eprintln!("DB Error: {:?}", e); 
            StatusCode::SERVICE_UNAVAILABLE
        })?; 

    tx.commit().await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let response_data = LinkCreate {
        url: link 
    }; 
    
    Ok(Json(response_data))
}