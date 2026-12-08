use loco_rs::cli;
use migration::Migrator;
use myapp::app::App;

#[tokio::main]
async fn main() -> loco_rs::Result<()> {
    // Load TURSO_* (and other) variables from .env
    dotenvy::dotenv().ok();
    cli::main::<App, Migrator>().await
}
