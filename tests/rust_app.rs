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

fn engine_fixture(work: &Path) -> std::path::PathBuf {
    let engines = work.join("engines");
    std::fs::create_dir(&engines).unwrap();
    let suffix = if cfg!(windows) { ".exe" } else { "" };
    let binary = engines.join(format!("gallery-dl{suffix}"));
    let status =
        std::process::Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
            .args(["--edition=2021"])
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/engine.rs"))
            .arg("-o")
            .arg(&binary)
            .status()
            .unwrap();
    assert!(status.success());
    for name in ["ffmpeg", "yt-dlp"] {
        std::fs::copy(&binary, engines.join(format!("{name}{suffix}"))).unwrap();
    }
    engines
}

async fn launch(work: &Path, engines: &Path, behavior: &str) -> (tokio::process::Child, Api) {
    let image = work.join("image.png");
    tokio::fs::write(&image, include_bytes!("../ui/brand/favicon-32.png"))
        .await
        .unwrap();
    let mut studio = Command::new(env!("CARGO_BIN_EXE_nuvel-studio"))
        .arg("--no-open")
        .env("NUVEL_PREFERENCES", work.join("preferences.json"))
        .env("NUVEL_ENGINE_DIR", engines)
        .env("NUVEL_FIXTURE_IMAGE", image)
        .env("NUVEL_FIXTURE_BEHAVIOR", behavior)
        .env("NUVEL_FIXTURE_READY", work.join("engine-ready"))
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
    (studio, api)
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

    let engines = engine_fixture(work.path());
    let (mut studio, api) = launch(work.path(), &engines, "").await;
    let origin = api.origin.as_str();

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
    for (language, settings) in [
        ("en", "Settings"),
        ("th", "การตั้งค่า"),
        ("ja", "設定"),
        ("zh-CN", "设置"),
    ] {
        let catalog = api.call("translations", json!([language])).await;
        assert_eq!(catalog["language"], language);
        assert_eq!(catalog["messages"]["Settings"], settings);
        assert!(catalog.get("catalogs").is_none());
    }
    assert!(api
        .call("translations", json!(["../en"]))
        .await
        .get("error")
        .is_some());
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

#[tokio::test]
async fn completed_album_images_survive_engine_failure_cancellation_and_resize_failure() {
    let work = tempfile::tempdir().unwrap();
    let engines = engine_fixture(work.path());
    for behavior in ["partial-error", "cancel", "resize-error"] {
        let run = work.path().join(behavior);
        tokio::fs::create_dir(&run).await.unwrap();
        let destination = run.join("downloads");
        tokio::fs::create_dir(&destination).await.unwrap();
        let original = include_bytes!("../ui/brand/favicon-32.png");
        tokio::fs::write(destination.join("finished.png"), b"existing file")
            .await
            .unwrap();
        let cookies = run.join("private-source.txt");
        let jar = b"# Netscape HTTP Cookie File\n.instagram.com\tTRUE\t/\tTRUE\t0\tsession\tsynthetic-only\n";
        tokio::fs::write(&cookies, jar).await.unwrap();
        let (mut studio, api) = launch(&run, &engines, behavior).await;
        let result = api.call("start_download",json!([{"url":"https://www.instagram.com/p/fixture","folder":destination,"mode":"image","quality":if behavior=="resize-error" {"640"} else {"best"},"cookies":"file","cookie_path":cookies}])).await;
        assert_eq!(result, json!({"ok":true}));
        if behavior == "cancel" {
            let deadline = Instant::now() + Duration::from_secs(10);
            while api.call("snapshot", json!([])).await["image_count"]
                .as_u64()
                .unwrap_or(0)
                < 1
            {
                assert!(
                    Instant::now() < deadline,
                    "fixture produced no completed image"
                );
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            api.call("cancel_download", json!([])).await;
        }
        let result = api.wait_for(&["error", "cancelled", "done"]).await;
        assert_eq!(
            result["phase"],
            if behavior == "cancel" {
                "cancelled"
            } else {
                "error"
            },
            "{result}"
        );
        assert_eq!(result["image_count"], 1, "{result}");
        assert_eq!(result["retained_count"], 1, "{result}");
        assert_eq!(
            tokio::fs::read(destination.join("finished (1).png"))
                .await
                .unwrap(),
            original
        );
        assert_eq!(
            tokio::fs::read(destination.join("finished.png"))
                .await
                .unwrap(),
            b"existing file"
        );
        assert_eq!(tokio::fs::read(&cookies).await.unwrap(), jar);
        assert_eq!(std::fs::read_dir(&destination).unwrap().count(), 2);
        studio.kill().await.unwrap();
    }
}

#[tokio::test]
async fn direct_images_use_scoped_cookies_and_export_browser_cookies_without_a_site_request() {
    let work = tempfile::tempdir().unwrap();
    let engines = engine_fixture(work.path());
    let destination = work.path().join("downloads");
    tokio::fs::create_dir(&destination).await.unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let location = format!("http://localhost:{}/target.png", address.port());
    let sources = Router::new()
        .route(
            "/image",
            get(|headers: axum::http::HeaderMap| async move {
                assert_eq!(headers.get(header::COOKIE).unwrap(), "session=synthetic");
                include_bytes!("../ui/brand/favicon-32.png").to_vec()
            }),
        )
        .route(
            "/redirect.png",
            get(move |headers: axum::http::HeaderMap| {
                let location = location.clone();
                async move {
                    assert_eq!(headers.get(header::COOKIE).unwrap(), "source=synthetic");
                    axum::response::Redirect::temporary(&location)
                }
            }),
        )
        .route(
            "/target.png",
            get(|headers: axum::http::HeaderMap| async move {
                assert!(
                    headers.get(header::COOKIE).is_none(),
                    "Unrelated redirect received cookies"
                );
                include_bytes!("../ui/brand/favicon-32.png").to_vec()
            }),
        );
    let server = tokio::spawn(async move { axum::serve(listener, sources).await.unwrap() });
    let (mut studio, api) = launch(work.path(), &engines, "").await;
    assert_eq!(api.call("start_download",json!([{"url":format!("http://{address}/image"),"folder":destination,"mode":"image","cookies":"firefox"}])).await,json!({"ok":true}));
    let result = api.wait_for(&["done", "error"]).await;
    assert_eq!(result["phase"], "done", "{result}");
    let cookies = work.path().join("private-source.txt");
    let jar=b"# Netscape HTTP Cookie File\n127.0.0.1\tFALSE\t/\tFALSE\t0\tsource\tsynthetic\nlocalhost\tFALSE\t/\tFALSE\t0\tunrelated\tsynthetic\n";
    tokio::fs::write(&cookies, jar).await.unwrap();
    assert_eq!(api.call("start_download",json!([{"url":format!("http://{address}/redirect.png"),"folder":destination,"mode":"image","cookies":"file","cookie_path":cookies}])).await,json!({"ok":true}));
    let result = api.wait_for(&["done", "error"]).await;
    assert_eq!(result["phase"], "done", "{result}");
    assert_eq!(tokio::fs::read(&cookies).await.unwrap(), jar);
    assert_eq!(std::fs::read_dir(&destination).unwrap().count(), 2);
    studio.kill().await.unwrap();
    server.abort();
}

#[tokio::test]
async fn completed_video_and_audio_survive_engine_failure_and_cancellation() {
    let work = tempfile::tempdir().unwrap();
    let engines = engine_fixture(work.path());
    for mode in ["video", "audio"] {
        for behavior in ["partial-error", "cancel"] {
            let run = work.path().join(format!("{mode}-{behavior}"));
            tokio::fs::create_dir(&run).await.unwrap();
            let destination = run.join("downloads");
            tokio::fs::create_dir(&destination).await.unwrap();
            let extension = if mode == "video" { "mp4" } else { "m4a" };
            let existing = destination.join(format!("finished.{extension}"));
            tokio::fs::write(&existing, b"existing").await.unwrap();
            let (mut studio, api) = launch(&run, &engines, behavior).await;
            api.start(
                "https://www.youtube.com/watch?v=fixture".into(),
                &destination,
                mode,
            )
            .await;
            if behavior == "cancel" {
                let deadline = Instant::now() + Duration::from_secs(10);
                while !run.join("engine-ready").is_file()
                    || api.call("snapshot", json!([])).await["percent"].as_f64() != Some(100.0)
                {
                    assert!(
                        Instant::now() < deadline,
                        "fixture never completed its file"
                    );
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                api.call("cancel_download", json!([])).await;
            }
            let result = api.wait_for(&["error", "cancelled", "done"]).await;
            assert_eq!(
                result["phase"],
                if behavior == "cancel" {
                    "cancelled"
                } else {
                    "error"
                },
                "{result}"
            );
            assert_eq!(result["retained_count"], 1, "{result}");
            assert_eq!(tokio::fs::read(&existing).await.unwrap(), b"existing");
            assert_eq!(
                tokio::fs::read(destination.join(format!("finished (1).{extension}")))
                    .await
                    .unwrap(),
                b"complete-media-fixture"
            );
            assert_eq!(std::fs::read_dir(&destination).unwrap().count(), 2);
            studio.kill().await.unwrap();
        }
    }
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn a_page_behind_an_mp4_link_is_left_to_the_media_engine() {
    let work = tempfile::tempdir().unwrap();
    let engines = engine_fixture(work.path());
    let destination = work.path().join("downloads");
    tokio::fs::create_dir(&destination).await.unwrap();
    let sources = Router::new().route("/page.mp4", get(|| async { "<!doctype html><video>" }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let source = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, sources).await.unwrap() });
    let (mut studio, api) = launch(work.path(), &engines, "").await;
    for link in ["page.mp4", "missing.mp4"] {
        api.start(format!("{source}/{link}"), &destination, "video")
            .await;
        let result = api.wait_for(&["done", "error"]).await;
        assert_eq!(result["phase"], "done", "{result}");
    }
    assert_eq!(names(&destination), ["finished (1).mp4", "finished.mp4"]);
    studio.kill().await.unwrap();
    server.abort();
}

#[tokio::test]
async fn albums_number_every_generated_name_in_download_order() {
    let work = tempfile::tempdir().unwrap();
    let engines = engine_fixture(work.path());
    let (mut studio, api) = launch(work.path(), &engines, "album").await;
    for (preset, name, expected) in [
        ("custom", "trip", ["trip-001.png", "trip-002.png"]),
        ("source", "", ["finished.png", "second.png"]),
    ] {
        let destination = work.path().join(preset);
        tokio::fs::create_dir(&destination).await.unwrap();
        let started = api
            .call(
                "start_download",
                json!([{"url":"https://www.instagram.com/p/fixture","folder":destination,
                    "mode":"image","name_preset":preset,"output_name":name}]),
            )
            .await;
        assert_eq!(started, json!({"ok":true}));
        let result = api.wait_for(&["done", "error"]).await;
        assert_eq!(result["phase"], "done", "{result}");
        assert_eq!(names(&destination), expected);
    }
    studio.kill().await.unwrap();
}

#[tokio::test]
async fn engine_failures_explain_the_cause_without_credentials() {
    let work = tempfile::tempdir().unwrap();
    let engines = engine_fixture(work.path());
    let destination = work.path().join("downloads");
    tokio::fs::create_dir(&destination).await.unwrap();
    let (mut studio, api) = launch(work.path(), &engines, "error-line").await;
    api.start(
        "https://www.youtube.com/watch?v=fixture".into(),
        &destination,
        "video",
    )
    .await;
    let result = api.wait_for(&["done", "error"]).await;
    let message = result["error"].as_str().unwrap();
    let (hint, detail) = message.split_once("\n\nรายละเอียด: ").expect(message);
    assert!(!hint.contains("completing 0 files"), "{message}");
    assert!(!hint.contains("yt-dlp"), "{message}");
    assert!(detail.contains("HTTP Error 410: Gone"), "{message}");
    assert!(detail.contains("media.example.invalid"), "{message}");
    assert!(!message.contains("synthetic-secret"), "{message}");
    assert!(!message.contains("private-warning"), "{message}");
    studio.kill().await.unwrap();
}

#[tokio::test]
async fn running_downloads_show_their_title_and_conversion() {
    let work = tempfile::tempdir().unwrap();
    let engines = engine_fixture(work.path());
    let destination = work.path().join("downloads");
    tokio::fs::create_dir(&destination).await.unwrap();
    let (mut studio, api) = launch(work.path(), &engines, "converting").await;
    api.start(
        "https://www.youtube.com/watch?v=fixture".into(),
        &destination,
        "video",
    )
    .await;
    let result = api.wait_for(&["processing", "done", "error"]).await;
    assert_eq!(result["phase"], "processing", "{result}");
    assert_eq!(result["title"], "Fixture ไทย", "{result}");
    assert_eq!(result["detail"], "กำลังรวมภาพและเสียง หรือแปลงไฟล์");
    api.call("cancel_download", json!([])).await;
    api.wait_for(&["cancelled"]).await;
    studio.kill().await.unwrap();
}

#[tokio::test]
async fn unavailable_previews_and_missing_folders_are_reported() {
    let work = tempfile::tempdir().unwrap();
    let engines = engine_fixture(work.path());
    let (mut studio, api) = launch(work.path(), &engines, "").await;
    for (url, mode, detail) in [
        (
            "https://www.youtube.com/playlist?list=fixture",
            "video",
            "ใช้ลิงก์คลิปโดยตรงเพื่อดูตัวอย่าง · คุณยังลองดาวน์โหลดลิงก์นี้ได้",
        ),
        (
            "https://www.instagram.com/p/fixture",
            "image",
            "โหมดภาพอ่านโพสต์หรืออัลบั้มเมื่อเริ่มดาวน์โหลด คุณภาพต้นฉบับจะเก็บไฟล์ตามที่ต้นทางส่งให้",
        ),
    ] {
        assert_eq!(
            api.call("analyze_url", json!([{"url":url,"mode":mode}]))
                .await,
            json!({"unavailable":true,"detail":detail})
        );
    }
    let link = "https://www.youtube.com/watch?v=fixture";
    let preview = api.call("analyze_url", json!([{"url":link}])).await;
    assert_eq!(preview["title"], "Fixture clip");
    assert_eq!(preview["resolutions"], json!([720]));
    let missing = work.path().join("missing");
    assert_eq!(
        api.call("save_preferences", json!([{"folder":missing}]))
            .await,
        json!({"error":"เลือกโฟลเดอร์ปลายทางที่มีอยู่ก่อน"})
    );
    assert!(!work.path().join("preferences.json").exists());

    api.start(
        "https://www.youtube.com/watch?v=fixture".into(),
        work.path(),
        "video",
    )
    .await;
    let result = api.wait_for(&["done", "error"]).await;
    assert_eq!(result["phase"], "done", "{result}");
    for folder in [&result["folder"], &result["history"][0]["folder"]] {
        assert!(!folder.as_str().unwrap().starts_with(r"\\?\"), "{folder}");
    }
    studio.kill().await.unwrap();
}
