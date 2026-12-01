use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, get, post, web};
use askama::Template;
use sqlx::{PgPool, postgres::PgPoolOptions};
use tracing_actix_web::TracingLogger;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    config::AppConfig,
    errors::AppError::{self},
    models::Post,
};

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

#[derive(Template)]
#[template(path = "post.html")]
struct PostTemplate {
    post: Post,
}

#[actix_web::get("/posts/{slug}")]
async fn post_detail(
    pool: actix_web::web::Data<PgPool>,
    slug: actix_web::web::Path<String>,
) -> Result<impl actix_web::Responder, AppError> {
    let post = sqlx::query_as::<_, Post>(
        "SELECT id, title, slug, summary, content_md, content_html, published, created_at, updated_at
        FROM posts
        WHERE slug = $1 AND published = TRUE",
    ).bind(slug.into_inner())
    .fetch_one(pool.get_ref()).await?;

    let html = PostTemplate { post }.render()?;
    Ok(actix_web::HttpResponse::Ok()
        .content_type("text/html; charsest=utf-8")
        .body(html))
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

#[post("/api/sync")]
async fn sync_post(
    req: HttpRequest,
    cfg: web::Data<AppConfig>,
    pool: web::Data<PgPool>,
    body: String,
) -> Result<impl Responder, AppError> {
    let token = req
        .headers()
        .get("X-Sync-Token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if token != cfg.app_sync_token {
        return Err(AppError::Unauthorized);
    }
    let parsed = markdown::parse_markdown_file(&body).map_err(AppError::BadRequest)?;
    sqlx::query(
        "INSERT INTO posts (title, slug, summary, content_md, content_html, published)
        VALUES ($1, $2, $3, $4, $5, $6)
        ON CONFLICT (slug) DO UPDATE SET
        title = EXCLUDED.title,
        summary = EXCLUDED.summary,
        content_md = EXCLUDED.content_md,
        content_html = EXCLUDED.content_html,
        published = EXCLUDED.published,
        updated_at = NOW()",
    )
    .bind(&parsed.title)
    .bind(&parsed.slug)
    .bind(&parsed.summary)
    .bind(&parsed.content_md)
    .bind(&parsed.content_html)
    .bind(parsed.published)
    .execute(pool.get_ref())
    .await?;

    tracing::info!(slug = %parsed.slug, "Synchronized Markdown file");
    Ok(HttpResponse::Ok().body(format!("Synchronized: {}", parsed.slug)))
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
            .service(post_detail)
            .service(sync_post)
    })
    .bind(&bind_addr)?
    .run()
    .await
}
