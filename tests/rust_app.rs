// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use axum::body::Body;
use axum::http::{header, Response};
use axum::routing::get;
use axum::Router;
use reqwest::Client;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

struct Api {
    client: Client,
    origin: String,
    token: String,
}

impl Api {
    async fn call(&self, method: &str, args: Value) -> Value {
        let response = self
            .client
            .post(format!("{}/api/{method}", self.origin))
            .header("X-Studio-Token", &self.token)
            .body(args.to_string())
            .header(header::CONTENT_TYPE, "application/json")
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap()
            .bytes()
            .await
            .unwrap();
        serde_json::from_slice(&response).unwrap()
    }

    async fn wait_for(&self, phases: &[&str]) -> Value {
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            let state = self.call("snapshot", json!([])).await;
            if state["phase"]
                .as_str()
                .is_some_and(|phase| phases.contains(&phase))
            {
                return state;
            }
            assert!(Instant::now() < deadline, "timed out in state {state}");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    async fn start(&self, url: String, folder: &Path, mode: &str) {
        assert_eq!(
            self.call(
                "start_download",
                json!([{"url":url,"folder":folder,"mode":mode}])
            )
            .await,
            json!({"ok":true})
        );
    }
}

#[tokio::test]
async fn standalone_rust_application_downloads_cancels_and_saves_preferences() {
    let work = tempfile::tempdir().unwrap();
    let folder = work.path().join("downloads");
    tokio::fs::create_dir(&folder).await.unwrap();
    let preferences = work.path().join("preferences.json");
    let video = vec![
        0, 0, 0, 16, b'f', b't', b'y', b'p', b'i', b's', b'o', b'm', 0, 0, 0, 0,
    ];
    let fixture = video.clone();
    let picture = include_bytes!("../ui/brand/favicon-32.png").to_vec();
    let image = picture.clone();
    let sources = Router::new()
        .route("/video.mp4", get(move || async move { fixture }))
        .route(
            "/picture.png",
            get(move || async move { ([(header::CONTENT_TYPE, "image/png")], image) }),
        )
        .route(
            "/stalled.mp4",
            get(|| async {
                tokio::time::sleep(Duration::from_secs(30)).await;
                Body::empty()
            }),
        )
        .route(
            "/truncated.mp4",
            get(|| async {
                Response::builder()
                    .header(header::CONTENT_LENGTH, 4096)
                    .body(Body::from("incomplete"))
                    .unwrap()
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let source = format!("http://{}", listener.local_addr().unwrap());
    let source_task = tokio::spawn(async move { axum::serve(listener, sources).await.unwrap() });

    let mut studio = Command::new(env!("CARGO_BIN_EXE_nuvel-studio"))
        .arg("--no-open")
        .env("NUVEL_PREFERENCES", &preferences)
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut stdout = BufReader::new(studio.stdout.take().unwrap()).lines();
    let address = tokio::time::timeout(Duration::from_secs(4), stdout.next_line())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let (origin, token) = address.split_once("/#").unwrap();
    let api = Api {
        client: Client::builder()
            .timeout(Duration::from_secs(6))
            .build()
            .unwrap(),
        origin: origin.into(),
        token: token.into(),
    };

    let html = api
        .client
        .get(origin)
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(html.contains("<title>NÜVEL Studio</title>"));
    assert_eq!(
        api.client
            .post(format!("{origin}/api/snapshot"))
            .header(header::CONTENT_TYPE, "application/json")
            .body("[]")
            .send()
            .await
            .unwrap()
            .status(),
        403
    );
    let snapshot = api.call("snapshot", json!([])).await;
    let revision = snapshot["catalog_revision"].clone();
    assert!(!snapshot["platforms"].as_array().unwrap().is_empty());
    let following = api.call("snapshot", json!([revision])).await;
    if following["catalog_revision"] == revision {
        assert!(following.get("platforms").is_none());
    }

    tokio::fs::write(folder.join("video.mp4"), b"existing")
        .await
        .unwrap();
    api.start(format!("{source}/video.mp4"), &folder, "video")
        .await;
    let result = api.wait_for(&["done", "error"]).await;
    assert_eq!(result["phase"], "done", "{result}");
    assert_eq!(result["history"][0]["title"], "video (1).mp4");
    assert_eq!(
        tokio::fs::read(folder.join("video (1).mp4")).await.unwrap(),
        video
    );
    assert_eq!(
        tokio::fs::read(folder.join("video.mp4")).await.unwrap(),
        b"existing"
    );

    api.start(format!("{source}/picture.png"), &folder, "image")
        .await;
    let result = api.wait_for(&["done", "error"]).await;
    assert_eq!(result["phase"], "done", "{result}");
    assert_eq!(result["image_count"], 1);
    assert_eq!(
        tokio::fs::read(folder.join("picture.png")).await.unwrap(),
        picture
    );
    let id = &result["history"][0]["id"];
    assert_eq!(
        api.call("remove_history", json!([id])).await,
        json!({"ok":true})
    );
    assert!(folder.join("picture.png").is_file());

    api.start(format!("{source}/stalled.mp4"), &folder, "video")
        .await;
    assert_eq!(
        api.call("cancel_download", json!([])).await,
        json!({"ok":true})
    );
    assert_eq!(
        api.wait_for(&["cancelled", "error"]).await["phase"],
        "cancelled"
    );
    assert!(!folder.join("stalled.mp4").exists());

    api.start(format!("{source}/truncated.mp4"), &folder, "video")
        .await;
    assert_eq!(api.wait_for(&["done", "error"]).await["phase"], "error");
    assert!(!folder.join("truncated.mp4").exists());
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 3);

    assert_eq!(
        api.call(
            "save_preferences",
            json!([{"folder":folder,"language":"en","theme":"light","cookies":"secret"}])
        )
        .await,
        json!({"ok":true})
    );
    let saved: Value =
        serde_json::from_slice(&tokio::fs::read(preferences).await.unwrap()).unwrap();
    assert_eq!(saved["theme"], "light");
    assert_eq!(saved["language"], "en");
    assert!(saved.get("cookies").is_none());
    studio.kill().await.unwrap();
    source_task.abort();
}
