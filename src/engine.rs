// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use crate::files;
use anyhow::{anyhow, bail, Context, Result};
use percent_encoding::percent_decode_str;
use reqwest::Url;
use serde::Deserialize;
use serde_json::{json, Value};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio_util::sync::CancellationToken;

const IMAGE_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "gif", "avif", "bmp", "tif", "tiff", "ico", "heic", "jxl",
];

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Video,
    Audio,
    Image,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Image => "image",
        }
    }
}

fn default_quality() -> String {
    "best".into()
}
fn default_cookies() -> String {
    "none".into()
}
fn default_mode() -> Mode {
    Mode::Video
}

#[derive(Debug, Deserialize)]
pub struct JobRequest {
    pub url: String,
    pub folder: PathBuf,
    #[serde(default = "default_mode")]
    pub mode: Mode,
    #[serde(default = "default_quality")]
    pub quality: String,
    #[serde(default = "default_cookies")]
    pub cookies: String,
    #[serde(default)]
    pub cookie_path: PathBuf,
    #[serde(default)]
    pub output_name: String,
    #[serde(default)]
    pub name_preset: String,
}

impl JobRequest {
    pub fn validate(&mut self) -> Result<Url> {
        self.url = self.url.trim().into();
        let url = parse_url(&self.url)?;
        self.folder = self
            .folder
            .canonicalize()
            .context("Choose an existing destination folder.")?;
        if !self.folder.is_dir() {
            bail!("Choose an existing destination folder.");
        }
        let choices = match self.mode {
            Mode::Video => &["4320", "2160", "1440", "1080", "720", "480", "360"][..],
            Mode::Audio => &["320", "256", "192", "128", "96"],
            Mode::Image => &["4096", "2560", "2048", "1920", "1280", "1024", "640"],
        };
        if self.quality != "best" && !choices.contains(&self.quality.as_str()) {
            bail!("Choose a supported quality setting.");
        }
        self.output_name = files::literal_name(&self.output_name)?;
        if self.name_preset.is_empty() {
            self.name_preset = if self.output_name.is_empty() {
                "source"
            } else {
                "custom"
            }
            .into();
        }
        if ![
            "source",
            "title",
            "title_date",
            "platform_date",
            "date_time",
            "random",
            "custom",
        ]
        .contains(&self.name_preset.as_str())
        {
            bail!("Choose a naming preset from the list.");
        }
        if self.name_preset == "custom" && self.output_name.is_empty() {
            self.name_preset = "source".into();
        }
        check_cookies(&self.cookies, &self.cookie_path)?;
        Ok(url)
    }

    pub fn quality_label(&self) -> String {
        match (self.mode, self.quality.as_str()) {
            (Mode::Video, "best") => "สูงสุดจากต้นทาง".into(),
            (_, "best") => "ต้นฉบับจากต้นทาง".into(),
            (Mode::Video, quality) => format!("ไม่เกิน {quality}p"),
            (Mode::Audio, quality) => format!("MP3 {quality} kbps"),
            (Mode::Image, quality) => format!("ด้านยาวไม่เกิน {quality}px"),
        }
    }
}

pub fn parse_url(value: &str) -> Result<Url> {
    let url = Url::parse(value.trim()).map_err(|_| anyhow!("Use an HTTP or HTTPS media link."))?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        bail!("Use an HTTP or HTTPS media link without embedded credentials.");
    }
    Ok(url)
}

fn check_cookies(cookies: &str, path: &Path) -> Result<()> {
    match cookies {
        "file" if !path.is_file() => bail!("Choose an existing cookies.txt file."),
        "file" | "none" | "chrome" | "edge" | "firefox" | "brave" | "opera" | "vivaldi"
        | "safari" => Ok(()),
        _ => bail!("Choose a supported cookie option."),
    }
}

fn apply_cookies(command: &mut Command, cookies: &str, path: &Path, stage: &Path) -> Result<()> {
    match cookies {
        "none" => {}
        "file" => {
            let copy = stage.join("cookies.txt");
            // The engine may rewrite its cookie jar. Keep the provided file read-only.
            std::fs::copy(path, &copy).context("Could not read cookies.txt.")?;
            command.arg("--cookies").arg(copy);
        }
        browser => {
            command.args(["--cookies-from-browser", browser]);
        }
    }
    Ok(())
}

pub fn tool(program: &str) -> OsString {
    let executable = if cfg!(windows) {
        format!("{program}.exe")
    } else {
        program.into()
    };
    let current = std::env::current_exe().ok();
    let root = current.as_deref().and_then(Path::parent);
    let bundled = root
        .into_iter()
        .flat_map(|root| [root.join("bin"), root.join("../Resources/bin")]);
    std::env::var_os("NUVEL_ENGINE_DIR")
        .map(PathBuf::from)
        .into_iter()
        .chain(bundled)
        .map(|folder| folder.join(&executable))
        .find(|candidate| candidate.is_file())
        .map(PathBuf::into_os_string)
        .unwrap_or_else(|| executable.into())
}

fn engine_process(program: &str) -> Command {
    let mut command = Command::new(tool(program));
    command.kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    command
}

pub async fn engine_output(program: &str, args: &[&str]) -> Option<String> {
    let mut command = engine_process(program);
    command.args(args).stderr(Stdio::null());
    let output = tokio::time::timeout(Duration::from_secs(8), command.output())
        .await
        .ok()?
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

pub type Progress<'a> = &'a (dyn Fn(Value) + Send + Sync);

pub async fn download(
    request: &JobRequest,
    url: &Url,
    client: &reqwest::Client,
    cancel: &CancellationToken,
    progress: Progress<'_>,
) -> Result<Vec<PathBuf>> {
    let staging = tempfile::Builder::new()
        .prefix(".studio-download-")
        .tempdir_in(&request.folder)?;
    let mut media = if let Some(filename) = direct_filename(request.mode, &request.cookies, url) {
        vec![
            download_direct(
                client,
                url,
                staging.path(),
                &filename,
                request.mode,
                cancel,
                progress,
            )
            .await?,
        ]
    } else {
        let result = external_media(
            request,
            url,
            staging.path(),
            &request.cookies,
            false,
            cancel,
            progress,
        )
        .await;
        match result {
            Err(original)
                if request.mode != Mode::Image
                    && !cancel.is_cancelled()
                    && crate::archive::status_link(url).is_some() =>
            {
                progress(
                    json!({"phase":"connecting","detail":"โพสต์บน X ใช้ไม่ได้ · กำลังค้นหาสำเนาจาก Web Archive","progress_known":false,"percent":0}),
                );
                let Some(recovered) =
                    crate::archive::recover(url, &request.quality, cancel).await?
                else {
                    return Err(original.context("ไม่พบสำเนาวิดีโอของโพสต์นี้ใน Web Archive"));
                };
                progress(json!({"source":"X · Web Archive","title":recovered.stem}));
                if request.mode == Mode::Video {
                    vec![
                        download_direct(
                            client,
                            &recovered.url,
                            staging.path(),
                            &format!("{}.mp4", recovered.stem),
                            request.mode,
                            cancel,
                            progress,
                        )
                        .await?,
                    ]
                } else {
                    let retry = staging.path().join("archive");
                    tokio::fs::create_dir(&retry).await?;
                    external_media(
                        request,
                        &recovered.url,
                        &retry,
                        "none",
                        true,
                        cancel,
                        progress,
                    )
                    .await?
                }
            }
            result => result?,
        }
    };
    if media.is_empty() {
        bail!("The media engine returned no supported files.");
    }
    progress(json!({"phase":"processing","detail":"กำลังเตรียมไฟล์ให้พร้อม","speed":"","eta":""}));

    let mut saved = Vec::new();
    let multiple = media.len() > 1;
    for (index, file) in media.drain(..).enumerate() {
        cancel_check(cancel)?;
        let source = file.file_stem().unwrap_or_default().to_string_lossy();
        let title = source
            .rsplit_once(" [")
            .map_or(source.as_ref(), |(title, _)| title);
        let mut stem = files::output_stem(
            &request.name_preset,
            &request.output_name,
            title,
            &source,
            url.host_str().unwrap_or("media"),
        );
        if multiple && request.name_preset == "custom" {
            stem.push_str(&format!(" - {}", index + 1));
        }
        let file = match request.mode {
            Mode::Image if request.quality != "best" => {
                resize_image(file, staging.path(), index, &request.quality, cancel).await?
            }
            Mode::Video if request.quality != "best" && file.parent() == Some(staging.path()) => {
                resize_video(file, staging.path(), &request.quality, cancel).await?
            }
            _ => file,
        };
        let folder = request.folder.clone();
        let cancelled = cancel.clone();
        saved.push(
            tokio::task::spawn_blocking(move || files::publish(&file, &folder, &stem, &cancelled))
                .await??,
        );
    }
    Ok(saved)
}

async fn external_media(
    request: &JobRequest,
    url: &Url,
    stage: &Path,
    cookies: &str,
    recovered: bool,
    cancel: &CancellationToken,
    progress: Progress<'_>,
) -> Result<Vec<PathBuf>> {
    let work = stage.join("media");
    tokio::fs::create_dir(&work).await?;
    let mut command = if request.mode == Mode::Image {
        let mut command = engine_process("gallery-dl");
        command
            .args([
                "--config-ignore",
                "-o",
                "extractor.netrc=false",
                "-o",
                "cache.file=:memory:",
                "--no-input",
                "--no-colors",
                "--quiet",
                "--http-timeout",
                "20",
                "--retries",
                "2",
                "--windows-filenames",
                "-D",
            ])
            .arg(&work)
            .args(["--Print", "after:nuvel-image:{_path}"]);
        command
    } else {
        media_command(request, &work, recovered)
    };
    apply_cookies(&mut command, cookies, &request.cookie_path, stage)?;
    command.arg("--").arg(url.as_str());
    let started = Instant::now();
    let mut last_progress = Instant::now()
        .checked_sub(Duration::from_secs(1))
        .unwrap_or(started);
    let mut count = 0;
    run_engine(command, cancel, |line| {
        if let Some(value) = line
            .strip_prefix("nuvel:")
            .and_then(|line| serde_json::from_str::<Value>(line).ok())
        {
            if last_progress.elapsed() >= Duration::from_millis(250) {
                let received = value["downloaded_bytes"].as_u64().unwrap_or_default();
                let total = value["total_bytes"]
                    .as_u64()
                    .or_else(|| value["total_bytes_estimate"].as_u64())
                    .unwrap_or_default();
                progress(transfer(received, total, started));
                last_progress = Instant::now();
            }
        } else if request.mode == Mode::Image && line.starts_with("nuvel-image:") {
            count += 1;
            progress(json!({"phase":"downloading","progress_known":false,"image_count":count}));
        }
    })
    .await?;
    let mut media = walkdir::WalkDir::new(&work)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file() && matches_mode(entry.path(), request.mode))
        .map(|entry| entry.into_path())
        .collect::<Vec<_>>();
    media.sort();
    Ok(media)
}

fn direct_filename(mode: Mode, cookies: &str, url: &Url) -> Option<String> {
    if cookies != "none" {
        return None;
    }
    let name = percent_decode_str(url.path_segments()?.next_back()?).decode_utf8_lossy();
    let extension = name.rsplit_once('.')?.1.to_ascii_lowercase();
    let direct = match mode {
        Mode::Video => extension == "mp4",
        Mode::Image => IMAGE_EXTENSIONS.contains(&extension.as_str()),
        Mode::Audio => false,
    };
    direct.then(|| files::sanitized(&name))
}

fn matches_mode(path: &Path, mode: Mode) -> bool {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match mode {
        Mode::Video => extension == "mp4",
        Mode::Image => IMAGE_EXTENSIONS.contains(&extension.as_str()),
        Mode::Audio => [
            "mp3", "aac", "m4a", "opus", "ogg", "vorbis", "wav", "flac", "aiff", "webm", "mp4",
        ]
        .contains(&extension.as_str()),
    }
}

async fn download_direct(
    client: &reqwest::Client,
    url: &Url,
    stage: &Path,
    name: &str,
    mode: Mode,
    cancel: &CancellationToken,
    progress: Progress<'_>,
) -> Result<PathBuf> {
    let operation = async {
        let mut response = client
            .get(url.clone())
            .send()
            .await
            .map_err(|_| anyhow!("Could not connect to the media source."))?;
        if response.status() != reqwest::StatusCode::OK {
            bail!("The media source did not return a complete file.");
        }
        let total = response.content_length().unwrap_or_default();
        let mut prefix = Vec::new();
        while prefix.len() < 8 {
            let Some(chunk) = response
                .chunk()
                .await
                .map_err(|_| anyhow!("The connection stopped before the file finished."))?
            else {
                break;
            };
            prefix.extend_from_slice(&chunk);
        }
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("");
        let valid = match mode {
            Mode::Video => prefix.get(4..8) == Some(b"ftyp"),
            Mode::Image => !prefix.is_empty() && content_type.starts_with("image/"),
            Mode::Audio => false,
        };
        if !valid {
            bail!("The link did not return the selected file type.");
        }
        let output = stage.join(name);
        let mut file = tokio::fs::File::create_new(&output).await?;
        let started = Instant::now();
        let mut last = started;
        let mut received = prefix.len() as u64;
        file.write_all(&prefix).await?;
        progress(transfer(received, total, started));
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| anyhow!("The connection stopped before the file finished."))?
        {
            file.write_all(&chunk).await?;
            received += chunk.len() as u64;
            if last.elapsed() >= Duration::from_millis(250) {
                progress(transfer(received, total, started));
                last = Instant::now();
            }
        }
        if total != 0 && received != total {
            bail!("The connection stopped before the file finished.");
        }
        file.flush().await?;
        progress(transfer(received, total, started));
        Ok(output)
    };
    tokio::select! { biased; _ = cancel.cancelled() => bail!("Download cancelled"), result = operation => result }
}

fn transfer(received: u64, total: u64, started: Instant) -> Value {
    let speed = received as f64 / started.elapsed().as_secs_f64().max(0.001);
    let percent = if total > 0 {
        (100.0 * received as f64 / total as f64).min(100.0)
    } else {
        0.0
    };
    let eta = if total > 0 && speed > 0.0 {
        let seconds = (total.saturating_sub(received) as f64 / speed) as u64;
        format!("{}:{:02}", seconds / 60, seconds % 60)
    } else {
        String::new()
    };
    json!({"phase":"downloading","detail":"กำลังดาวน์โหลด","progress_known":total > 0,
        "downloaded_bytes":received,"total_bytes":total,"percent":percent,
        "speed":format!("{:.1} MB/s", speed / 1_048_576.0),"eta":eta})
}

fn media_command(request: &JobRequest, work: &Path, recovered: bool) -> Command {
    let mut command = engine_process("yt-dlp");
    command.args([
        "--ignore-config",
        "--no-cache-dir",
        "--no-playlist",
        "--socket-timeout",
        "20",
        "--newline",
        "--progress",
        "--progress-template",
        "download:nuvel:%(progress)j",
        "--windows-filenames",
    ]);
    let ffmpeg = tool("ffmpeg");
    if Path::new(&ffmpeg).is_absolute() {
        command.arg("--ffmpeg-location").arg(ffmpeg);
    }
    match request.mode {
        Mode::Video => {
            let limit = if request.quality == "best" {
                String::new()
            } else {
                format!("[height<={}]", request.quality)
            };
            let format = format!("bestvideo*{limit}+bestaudio/best{limit}");
            command.args([
                "-f",
                &format,
                "--merge-output-format",
                "mp4",
                "--recode-video",
                "mp4",
            ]);
        }
        Mode::Audio => {
            command.args(["-f", "bestaudio/best", "-x"]);
            if request.quality != "best" {
                command.args([
                    "--audio-format",
                    "mp3",
                    "--audio-quality",
                    &format!("{}K", request.quality),
                ]);
            }
        }
        Mode::Image => unreachable!(),
    }
    let filename = if recovered {
        "%(autonumber)06d/X-%(id)s [recovered].%(ext)s"
    } else {
        "%(autonumber)06d/%(title).150B [%(extractor_key)s-%(id)s].%(ext)s"
    };
    command.arg("-o").arg(work.join(filename));
    command
}

async fn resize_video(
    path: PathBuf,
    stage: &Path,
    height: &str,
    cancel: &CancellationToken,
) -> Result<PathBuf> {
    let output = stage.join("converted.mp4");
    let filter = format!("scale=-2:trunc(min(ih\\,{height})/2)*2");
    let mut command = engine_process("ffmpeg");
    command
        .args(["-nostdin", "-hide_banner", "-loglevel", "error", "-i"])
        .arg(path)
        .args([
            "-map", "0:v:0", "-map", "0:a?", "-vf", &filter, "-pix_fmt", "yuv420p", "-c:a", "aac",
        ])
        .arg(&output);
    run_engine(command, cancel, |_| {})
        .await
        .context("Could not apply the video quality ceiling.")?;
    Ok(output)
}

async fn resize_image(
    path: PathBuf,
    stage: &Path,
    index: usize,
    quality: &str,
    cancel: &CancellationToken,
) -> Result<PathBuf> {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("png");
    let output = stage.join(format!("resized-{index}.{extension}"));
    let mut command = engine_process("ffmpeg");
    let filter = format!(
        "scale=w=min(iw\\,{quality}):h=min(ih\\,{quality}):force_original_aspect_ratio=decrease"
    );
    command
        .args(["-nostdin", "-hide_banner", "-loglevel", "error", "-i"])
        .arg(path)
        .args(["-vf", &filter, "-threads", "1"])
        .arg(&output);
    // FFmpeg needs a sequence/animation encoder for some image formats. Failure leaves the source staged.
    run_engine(command, cancel, |_| {})
        .await
        .context("Could not resize the image.")?;
    Ok(output)
}

async fn run_engine(
    mut command: Command,
    cancel: &CancellationToken,
    mut line: impl FnMut(&str) + Send,
) -> Result<()> {
    cancel_check(cancel)?;
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(unix)]
    command.process_group(0);
    let program = Path::new(command.as_std().get_program())
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut child = command.spawn().with_context(|| {
        format!("Could not start {program}. Check the installed media engines.")
    })?;
    let stdout = child
        .stdout
        .take()
        .context("The media engine progress pipe was unavailable.")?;
    let read_status = async {
        let mut lines = BufReader::new(stdout).lines();
        while let Some(text) = lines.next_line().await? {
            line(&text);
        }
        child.wait().await
    };
    let result = tokio::select! {
        biased;
        _ = cancel.cancelled() => None,
        status = read_status => Some(status),
    };
    match result {
        Some(Ok(status)) if status.success() => Ok(()),
        Some(Ok(_)) => bail!("{program} could not complete this download. Check the link, engine version and cookie settings."),
        Some(Err(error)) => {
            stop_process(&mut child).await;
            Err(error.into())
        }
        None => {
            stop_process(&mut child).await;
            bail!("Download cancelled");
        }
    }
}

async fn stop_process(child: &mut Child) {
    if let Some(id) = child.id() {
        #[cfg(unix)]
        {
            let _ = nix::sys::signal::killpg(
                nix::unistd::Pid::from_raw(id as i32),
                nix::sys::signal::Signal::SIGKILL,
            );
        }
        #[cfg(windows)]
        {
            let _ = tokio::time::timeout(
                Duration::from_secs(3),
                Command::new("taskkill")
                    .args(["/PID", &id.to_string(), "/T", "/F"])
                    .kill_on_drop(true)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status(),
            )
            .await;
        }
    }
    let _ = child.kill().await;
}

fn cancel_check(cancel: &CancellationToken) -> Result<()> {
    if cancel.is_cancelled() {
        bail!("Download cancelled");
    }
    Ok(())
}

#[derive(Deserialize)]
pub struct MetadataRequest {
    url: String,
    #[serde(default = "default_mode")]
    mode: Mode,
    #[serde(default = "default_cookies")]
    cookies: String,
    #[serde(default)]
    cookie_path: PathBuf,
}

pub async fn metadata(request: MetadataRequest, stop: &CancellationToken) -> Result<Value> {
    let url = parse_url(&request.url)?;
    check_cookies(&request.cookies, &request.cookie_path)?;
    if let Some(name) = direct_filename(request.mode, &request.cookies, &url) {
        let (title, format) = name.rsplit_once('.').unwrap_or((&name, ""));
        return Ok(
            json!({"title":title,"source":url.host_str(),"formats":[format],"resolutions":[]}),
        );
    }
    if request.mode == Mode::Image {
        return Ok(
            json!({"title":url.host_str(),"source":url.host_str(),"formats":[],"resolutions":[]}),
        );
    }
    let staging = tempfile::tempdir()?;
    let mut command = engine_process("yt-dlp");
    command.args([
        "--ignore-config",
        "--no-cache-dir",
        "--no-playlist",
        "--socket-timeout",
        "10",
        "--dump-single-json",
    ]);
    apply_cookies(
        &mut command,
        &request.cookies,
        &request.cookie_path,
        staging.path(),
    )?;
    command.arg("--").arg(url.as_str());
    let cancel = stop.child_token();
    let timer = cancel.clone();
    let timeout = tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(20)).await;
        timer.cancel();
    });
    let mut info = None;
    let result = run_engine(command, &cancel, |line| {
        if let Ok(value) = serde_json::from_str::<Value>(line) {
            info = Some(value);
        }
    })
    .await;
    timeout.abort();
    result?;
    let info = info.context("The source returned no metadata.")?;
    let formats = info["formats"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let resolutions = formats
        .iter()
        .filter_map(|value| value["height"].as_u64())
        .collect::<std::collections::BTreeSet<_>>();
    let extensions = formats
        .iter()
        .filter_map(|value| value["ext"].as_str())
        .collect::<std::collections::BTreeSet<_>>();
    Ok(
        json!({"title":info["title"],"source":info["extractor_key"],"duration":info["duration"],
              "thumbnail":info["thumbnail"],"resolutions":resolutions,"formats":extensions}),
    )
}
