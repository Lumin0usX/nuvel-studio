// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use super::auth::{apply_cookies, browser_cookie_domain};
use super::direct::{check_image_size, image_extension, platform_label};
use super::*;
use std::path::Path;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;

fn request(folder: &Path, url: String) -> JobRequest {
    JobRequest {
        url,
        folder: folder.into(),
        mode: Mode::Image,
        quality: "best".into(),
        cookies: "none".into(),
        cookie_path: PathBuf::new(),
        output_name: String::new(),
        name_preset: "source".into(),
    }
}

#[test]
fn direct_windows_device_names_keep_the_media_extension_after_sanitizing() {
    assert_eq!(
        direct_filename(
            Mode::Video,
            "none",
            &Url::parse("https://example.invalid/CON.mp4").unwrap()
        )
        .as_deref(),
        Some("media.mp4")
    );
}

#[test]
fn direct_image_detection_uses_bytes_and_restores_heif_and_unknown_host_probing() {
    assert_eq!(
        image_extension(include_bytes!("../../ui/brand/favicon-32.png")),
        Some("png")
    );
    assert!(image_extension(b"<html>not an image</html>").is_none());
    let url = Url::parse("https://example.invalid/photo.heif").unwrap();
    assert!(direct_filename(Mode::Image, "none", &url).is_some());
    assert!(!image_post_host(
        &Url::parse("https://example.invalid/image?id=1").unwrap()
    ));
    assert!(image_post_host(
        &Url::parse("https://www.instagram.com/p/fixture").unwrap()
    ));
    assert!(check_image_size(Mode::Image, MAX_IMAGE_BYTES).is_ok());
    assert!(check_image_size(Mode::Image, MAX_IMAGE_BYTES + 1).is_err());
    assert!(check_image_size(Mode::Video, MAX_IMAGE_BYTES + 1).is_ok());
}

#[test]
fn generated_names_use_the_platform_instead_of_its_address() {
    for (link, label) in [
        ("https://m.youtube.com/watch?v=fixture", "YouTube"),
        ("https://x.com/user/status/123450", "X"),
        ("https://www.example.invalid/clip", "example.invalid"),
        ("https://notyoutube.com/clip", "notyoutube.com"),
    ] {
        assert_eq!(platform_label(&Url::parse(link).unwrap()), label);
    }
}

#[test]
fn browser_cookies_include_the_parent_domain_of_a_media_host() {
    for (host, domain) in [
        ("i.example.com", ".example.com"),
        ("example.com", ".example.com"),
        ("img.example.co.uk", ".example.co.uk"),
        ("cdn.shop.example.jp", ".example.jp"),
        ("127.0.0.1", "127.0.0.1"),
        ("[::1]", "[::1]"),
        ("localhost", "localhost"),
    ] {
        assert_eq!(browser_cookie_domain(host), domain);
    }
}

#[test]
fn cookie_copies_live_outside_media_and_are_removed_after_use() {
    let work = tempfile::tempdir().unwrap();
    let source = work.path().join("source.txt");
    std::fs::write(&source, b"synthetic cookie fixture").unwrap();
    let mut command = Command::new("not-executed");
    let guard = apply_cookies(&mut command, "file", &source)
        .unwrap()
        .unwrap();
    let copy = guard.path().join("cookies.txt");
    assert!(!copy.starts_with(work.path()));
    assert_eq!(std::fs::read(&copy).unwrap(), b"synthetic cookie fixture");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(copy.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    }
    drop(guard);
    assert!(!copy.exists());
    assert_eq!(std::fs::read(source).unwrap(), b"synthetic cookie fixture");
}

#[tokio::test]
async fn extensionless_images_work_without_an_image_content_type_or_external_engine() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = [0; 4096];
        assert!(socket.read(&mut request).await.unwrap() > 0);
        let image = include_bytes!("../../ui/brand/favicon-32.png");
        socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/octet-stream\r\nConnection: close\r\n\r\n",image.len()).as_bytes()).await.unwrap();
        socket.write_all(image).await.unwrap();
    });
    let folder = tempfile::tempdir().unwrap();
    let mut request = request(folder.path(), format!("http://{address}/image?id=1"));
    let url = request.validate().unwrap();
    let files = download(
        &request,
        &url,
        &media_client().unwrap(),
        &CancellationToken::new(),
        &|_| {},
    )
    .await
    .unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].extension().unwrap(), "png");
    assert_eq!(
        std::fs::read(&files[0]).unwrap(),
        include_bytes!("../../ui/brand/favicon-32.png")
    );
    server.await.unwrap();
}

#[tokio::test]
async fn oversized_image_headers_are_rejected_before_creating_a_file() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = [0; 4096];
        assert!(socket.read(&mut request).await.unwrap() > 0);
        socket
            .write_all(
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    MAX_IMAGE_BYTES + 1
                )
                .as_bytes(),
            )
            .await
            .unwrap();
    });
    let folder = tempfile::tempdir().unwrap();
    let mut request = request(folder.path(), format!("http://{address}/photo.png"));
    let url = request.validate().unwrap();
    let error = download(
        &request,
        &url,
        &media_client().unwrap(),
        &CancellationToken::new(),
        &|_| {},
    )
    .await
    .unwrap_err();
    assert!(error.to_string().contains("256 MB"), "{error}");
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
    server.await.unwrap();
}

#[tokio::test]
async fn apng_resize_keeps_frames_and_never_reuses_the_input_path() {
    let stage = tempfile::tempdir().unwrap();
    let source = stage.path().join("resized-0.png");
    let original = include_bytes!("../../tests/fixtures/animated.png");
    std::fs::write(&source, original).unwrap();
    let output = resize_image(
        source.clone(),
        stage.path(),
        0,
        "640",
        &CancellationToken::new(),
    )
    .await
    .unwrap();
    let png = crate::png_info::read(&output).unwrap().unwrap();
    assert_eq!(png.frames, 2);
    assert!(png.width.max(png.height) <= 640);
    assert_eq!(png.plays, 0);
    assert_eq!(std::fs::read(source).unwrap(), original);
}
