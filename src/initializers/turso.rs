//! Turso connection (remote, over HTTPS).
//!
//! Use this connection (not `SeaORM`'s `ctx.db`) for data that must live in Turso.
//!
//! Why not an embedded replica: `libsql`'s replica mode bundles its own SQLite,
//! which clashes at link time with the SQLite that SeaORM/sqlx bundles
//! ("duplicate symbol: sqlite3_..."). Remote mode has no C code, so both coexist.

use std::sync::Arc;

use async_trait::async_trait;
use axum::{Extension, Router as AxumRouter};
use loco_rs::{
    app::{AppContext, Initializer},
    environment::Environment,
    Error, Result,
};
use tracing::{info, warn};

/// Shared handle to the Turso database. Clone it freely.
#[derive(Clone)]
pub struct Turso(pub Arc<libsql::Database>);

impl Turso {
    /// A new connection for running queries.
    ///
    /// # Errors
    /// Fails if the connection to Turso cannot be opened.
    pub fn conn(&self) -> Result<libsql::Connection> {
        self.0.connect().map_err(|e| Error::string(&e.to_string()))
    }
}

pub struct TursoInitializer;

fn env(name: &str) -> Result<String> {
    std::env::var(name).map_err(|_| Error::string(&format!("{name} is not set (see .env)")))
}

#[async_trait]
impl Initializer for TursoInitializer {
    fn name(&self) -> String {
        "turso".to_string()
    }

    async fn after_routes(&self, router: AxumRouter, ctx: &AppContext) -> Result<AxumRouter> {
        // Tests (e.g. in GitHub Actions) run without Turso credentials:
        // skip the connection there instead of failing to boot.
        if ctx.environment == Environment::Test && std::env::var("TURSO_DATABASE_URL").is_err() {
            warn!("TURSO_DATABASE_URL not set: Turso is disabled in this test run");
            return Ok(router);
        }

        let url = env("TURSO_DATABASE_URL")?;
        let token = env("TURSO_AUTH_TOKEN")?;

        let db = libsql::Builder::new_remote(url, token)
            .build()
            .await
            .map_err(|e| Error::string(&e.to_string()))?;

        let turso = Turso(Arc::new(db));
        // Fail fast at startup if the URL or token is wrong.
        turso
            .conn()?
            .query("SELECT 1", ())
            .await
            .map_err(|e| Error::string(&format!("cannot reach Turso: {e}")))?;
        info!("turso connected");

        // Tables kept in Turso. IF NOT EXISTS makes this safe on every start.
        turso
            .conn()?
            .execute(
                "CREATE TABLE IF NOT EXISTS todo (
                    id         INTEGER PRIMARY KEY AUTOINCREMENT,
                    title      TEXT    NOT NULL,
                    created_at TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP
                )",
                (),
            )
            .await
            .map_err(|e| Error::string(&format!("cannot create todo table: {e}")))?;

        // Available in controllers via `Extension<Turso>`,
        // and in tasks/workers via `ctx.shared_store.get::<Turso>()`.
        ctx.shared_store.insert(turso.clone());
        Ok(router.layer(Extension(turso)))
    }
}
