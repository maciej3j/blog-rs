use actix_web::{App, HttpResponse, HttpServer, get};
use askama::Template;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tracing_actix_web::TracingLogger;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

use crate::{config::AppConfig, errors::AppError, models::Post};

mod config;
mod errors;
mod markdown;
mod models;
use actix_files as fs;

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    posts: Vec<Post>,
}

#[get("/")]
async fn index(pool: actix_web::web::Data<PgPool>) -> Result<impl actix_web::Responder, AppError> {
    let posts = sqlx::query_as::<_, Post>(
        "SELECT id, title, slug, summary, content_md, content_html, published, created_at, updated_at
        FROM posts
        WHERE published = TRUE
        ORDER BY created_at DESC",
    ).fetch_all(pool.get_ref()).await?;
    let html = IndexTemplate { posts }.render()?;
    Ok(HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(html))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let configuration = AppConfig::from_env().expect("Failed to read configuration from .env");

    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();
    tracing::info!("Connecting with database...");

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&configuration.database_url)
        .await
        .expect("Failed to connect with database.");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to migrate database.");

    let bind_addr = format!("{}:{}", configuration.host, configuration.port);
    tracing::info!("Server started at http://{}", bind_addr);

    let cfg_data = actix_web::web::Data::new(configuration);
    let pool_data = actix_web::web::Data::new(pool);

    HttpServer::new(move || {
        App::new()
            .wrap(TracingLogger::default())
            .app_data(cfg_data.clone())
            .app_data(pool_data.clone())
            .service(fs::Files::new("/static", "./static"))
            .service(index)
    })
    .bind(&bind_addr)?
    .run()
    .await
}
