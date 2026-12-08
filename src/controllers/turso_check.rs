//! GET /turso/ping: proves the Turso connection works.
use axum::Extension;
use loco_rs::prelude::*;

use crate::initializers::turso::Turso;

#[debug_handler]
async fn ping(Extension(turso): Extension<Turso>) -> Result<Response> {
    let conn = turso.conn()?;
    let mut rows = conn
        .query("SELECT sqlite_version()", ())
        .await
        .map_err(|e| Error::string(&e.to_string()))?;
    let version: String = match rows
        .next()
        .await
        .map_err(|e| Error::string(&e.to_string()))?
    {
        Some(row) => row.get(0).map_err(|e| Error::string(&e.to_string()))?,
        None => String::new(),
    };
    format::json(serde_json::json!({ "ok": true, "sqlite_version": version }))
}

pub fn routes() -> Routes {
    Routes::new().prefix("/turso").add("/ping", get(ping))
}
