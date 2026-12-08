//! Todo list stored in Turso.
//!
//! GET  /todos              list + add form
//! GET  /todos?edit={id}    same list, with that todo shown as an edit form
//! POST /todos              add a todo        (form field: title)
//! POST /todos/{id}         rename a todo     (form field: title)
//! POST /todos/{id}/delete  remove a todo
//!
//! Plain HTML forms that redirect back to /todos, so no JavaScript is needed.
use axum::{
    extract::{Form, Query},
    Extension,
};
use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};

use crate::initializers::turso::Turso;

const MAX_TITLE_LEN: usize = 200;

#[derive(Serialize)]
struct Todo {
    id: i64,
    title: String,
    created_at: String,
}

/// Form body for both adding and editing.
#[derive(Deserialize)]
pub struct TodoForm {
    title: String,
}

#[derive(Deserialize)]
pub struct IndexParams {
    edit: Option<i64>,
}

/// Trimmed title, or `None` if it is empty or too long.
fn clean_title(raw: &str) -> Option<&str> {
    let title = raw.trim();
    (!title.is_empty() && title.chars().count() <= MAX_TITLE_LEN).then_some(title)
}

// Takes the error by value so it can be passed straight to `map_err`.
#[allow(clippy::needless_pass_by_value)]
fn db_err(e: libsql::Error) -> Error {
    Error::string(&e.to_string())
}

#[debug_handler]
async fn index(
    ViewEngine(v): ViewEngine<TeraView>,
    Extension(turso): Extension<Turso>,
    Query(params): Query<IndexParams>,
) -> Result<Response> {
    let conn = turso.conn()?;
    let mut rows = conn
        .query(
            "SELECT id, title, created_at FROM todo ORDER BY id DESC",
            (),
        )
        .await
        .map_err(db_err)?;

    let mut todos = Vec::new();
    while let Some(row) = rows.next().await.map_err(db_err)? {
        todos.push(Todo {
            id: row.get(0).map_err(db_err)?,
            title: row.get(1).map_err(db_err)?,
            created_at: row.get(2).map_err(db_err)?,
        });
    }

    format::render().view(
        &v,
        "todos/index.html",
        data!({ "todos": todos, "editing": params.edit }),
    )
}

#[debug_handler]
async fn add(Extension(turso): Extension<Turso>, Form(form): Form<TodoForm>) -> Result<Response> {
    if let Some(title) = clean_title(&form.title) {
        turso
            .conn()?
            .execute("INSERT INTO todo (title) VALUES (?1)", [title])
            .await
            .map_err(db_err)?;
    }
    format::redirect("/todos")
}

#[debug_handler]
async fn update(
    Extension(turso): Extension<Turso>,
    Path(id): Path<i64>,
    Form(form): Form<TodoForm>,
) -> Result<Response> {
    // An empty or too-long title keeps the old one.
    if let Some(title) = clean_title(&form.title) {
        turso
            .conn()?
            .execute(
                "UPDATE todo SET title = ?1 WHERE id = ?2",
                libsql::params![title, id],
            )
            .await
            .map_err(db_err)?;
    }
    format::redirect("/todos")
}

#[debug_handler]
async fn remove(Extension(turso): Extension<Turso>, Path(id): Path<i64>) -> Result<Response> {
    turso
        .conn()?
        .execute("DELETE FROM todo WHERE id = ?1", [id])
        .await
        .map_err(db_err)?;
    format::redirect("/todos")
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/todos")
        .add("/", get(index))
        .add("/", post(add))
        .add("/{id}", post(update))
        .add("/{id}/delete", post(remove))
}
