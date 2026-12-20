// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use crate::app::Studio;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use std::io;
use std::path::{Component, Path as FilePath, PathBuf};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

#[derive(Clone)]
struct WebState {
    studio: Studio,
    ui: PathBuf,
    host: String,
    token: String,
}

pub async fn start(
    studio: Studio,
    ui: PathBuf,
    stop: CancellationToken,
) -> io::Result<(String, JoinHandle<io::Result<()>>)> {
    let listener = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).await?;
    let host = listener.local_addr()?.to_string();
    let token = Uuid::new_v4().simple().to_string();
    let url = format!("http://{host}/#{token}");
    studio.scan_engines();
    let router = Router::new()
        .route("/", get(index))
        .route("/api/{method}", post(api))
        .route("/{*path}", get(asset))
        .layer(DefaultBodyLimit::max(32768))
        .with_state(WebState {
            studio,
            ui,
            host,
            token,
        });
    let server = tokio::spawn(async move {
        axum::serve(listener, router)
            .with_graceful_shutdown(stop.cancelled_owned())
            .await
    });
    Ok((url, server))
}

fn local_request(state: &WebState, headers: &HeaderMap) -> bool {
    headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        == Some(state.host.as_str())
}

async fn index(State(state): State<WebState>, headers: HeaderMap) -> Response {
    load(&state, &headers, "index.html").await
}

async fn asset(
    State(state): State<WebState>,
    Path(path): Path<String>,
    headers: HeaderMap,
) -> Response {
    load(&state, &headers, &path).await
}

async fn load(state: &WebState, headers: &HeaderMap, name: &str) -> Response {
    if !local_request(state, headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let path = FilePath::new(name);
    if name.contains('\\')
        || !path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
    {
        return StatusCode::NOT_FOUND.into_response();
    }
    let allowed = if path.components().count() == 1 {
        matches!(
            name,
            "index.html"
                | "studio.css"
                | "studio.js"
                | "i18n.js"
                | "theme.js"
                | "appearance.js"
                | "fonts.js"
                | "fonts.css"
                | "font-catalog.js"
        )
    } else {
        path.components().count() == 2
            && match path.components().next() {
                Some(Component::Normal(name)) if name == "fonts" => {
                    path.extension().is_some_and(|ext| ext == "ttf")
                }
                Some(Component::Normal(name)) if name == "brand" => path
                    .extension()
                    .is_some_and(|ext| ext == "svg" || ext == "png" || ext == "ico"),
                _ => false,
            }
    };
    if !allowed {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Ok(bytes) = tokio::fs::read(state.ui.join(path)).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mime = mime_guess::from_path(path)
        .first_or_octet_stream()
        .to_string();
    Response::builder()
        .header(header::CONTENT_TYPE, mime)
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::REFERRER_POLICY, "no-referrer")
        .body(Body::from(bytes))
        .unwrap()
}

async fn api(
    State(state): State<WebState>,
    Path(method): Path<String>,
    headers: HeaderMap,
    Json(arguments): Json<Vec<Value>>,
) -> Response {
    let authorized = local_request(&state, &headers)
        && headers
            .get("X-Studio-Token")
            .and_then(|value| value.to_str().ok())
            == Some(state.token.as_str());
    if !authorized {
        return StatusCode::FORBIDDEN.into_response();
    }
    let value = state
        .studio
        .invoke(&method, arguments)
        .await
        .unwrap_or_else(|error| json!({"error":error.to_string()}));
    ([(header::CACHE_CONTROL, "no-store")], Json(value)).into_response()
}
