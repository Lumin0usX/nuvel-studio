// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use crate::{engine, files, install::Installed, updates::Updates};
use anyhow::{Context, Result};
use jiff::Zoned;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

#[derive(Clone)]
pub struct Studio(Arc<Inner>);

struct Inner {
    client: reqwest::Client,
    translations: crate::localization::Catalogs,
    state: Mutex<State>,
    preferences_path: PathBuf,
    stop: CancellationToken,
    exit: CancellationToken,
    installed: Option<Installed>,
    updates: Updates,
    startup_ready: Option<PathBuf>,
}

struct State {
    job: Value,
    history: Vec<Value>,
    preferences: Value,
    catalog: Value,
    catalog_revision: String,
    video_version: Option<String>,
    image_modules: Option<Vec<String>>,
    active: Option<CancellationToken>,
    worker: Option<tokio::task::JoinHandle<()>>,
}

impl Studio {
    pub fn new(ui: &Path, installed: Option<Installed>) -> Result<Self> {
        let html = std::fs::read_to_string(ui.join("index.html"))
            .context("The NÜVEL interface is missing.")?;
        let (_, seed) = html
            .split_once("<script id=\"platform-seed\" type=\"application/json\">")
            .context("Missing source catalog.")?;
        let (seed, _) = seed
            .split_once("</script>")
            .context("Incomplete source catalog.")?;
        let catalog = serde_json::from_str(seed)?;
        let preferences_path = files::preferences_path();
        let preferences = files::load_preferences(&preferences_path);
        let stop = CancellationToken::new();
        Ok(Self(Arc::new(Inner {
            client: engine::media_client()?,
            translations: crate::localization::Catalogs::load(ui)?,
            state: Mutex::new(State {
                job: json!({"phase":"idle","percent":0,"folder":preferences["folder"]}),
                history: Vec::new(),
                preferences,
                catalog,
                catalog_revision: Uuid::new_v4().to_string(),
                video_version: None,
                image_modules: None,
                active: None,
                worker: None,
            }),
            preferences_path,
            updates: Updates::new(installed.clone(), stop.clone()),
            installed,
            startup_ready: std::env::var_os(crate::install::STARTUP_READY).map(PathBuf::from),
            stop,
            exit: CancellationToken::new(),
        })))
    }

    pub fn scan_engines(&self) {
        let app = self.clone();
        tokio::spawn(async move {
            let (video, extractors, image) = tokio::join!(
                engine::engine_output("yt-dlp", &["--ignore-config", "--version"]),
                engine::engine_output("yt-dlp", &["--ignore-config", "--list-extractors"]),
                engine::engine_output("gallery-dl", &["--config-ignore", "--list-modules"]),
            );
            let modules = image.map(|text| {
                text.split_whitespace()
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            });
            let mut state = app.0.state.lock().await;
            update_catalog(
                &mut state.catalog,
                extractors.as_deref(),
                modules.as_deref(),
            );
            state.video_version = video;
            state.image_modules = modules;
            state.catalog_revision = Uuid::new_v4().to_string();
        });
    }

    async fn snapshot(&self, revision: Option<&str>) -> Value {
        let state = self.0.state.lock().await;
        let mut result = state.job.clone();
        result["history"] = json!(state.history);
        result["preferences"] = state.preferences.clone();
        result["catalog_revision"] = json!(state.catalog_revision);
        result["app_update"] = self.0.updates.snapshot().await;
        result["app_update"]["uninstall_supported"] = json!(self.0.installed.is_some());
        if revision != Some(state.catalog_revision.as_str()) {
            result["platforms"] = state.catalog.clone();
            result["version"] = json!(state.video_version);
            result["image_engine"] = json!({"available":state.image_modules.is_some(),
                "modules":state.image_modules.as_deref().unwrap_or_default()});
        }
        result
    }

    async fn start_download(&self, input: Value) -> Result<Value> {
        let mut request = serde_json::from_value::<engine::JobRequest>(input)
            .context("Invalid download options")?;
        let url = request.validate()?;
        let mut state = self.0.state.lock().await;
        if self.0.stop.is_cancelled() || self.0.exit.is_cancelled() {
            anyhow::bail!("NÜVEL Studio is closing.");
        }
        if state.active.is_some() {
            anyhow::bail!("มีงานกำลังทำอยู่ กรุณารอให้งานเสร็จก่อน");
        }
        let source = url.host_str().unwrap_or("media").to_owned();
        state.job = json!({
            "phase":"connecting","percent":0,"title":source,"detail":"กำลังอ่านข้อมูล","source":source,
            "folder":files::display(&request.folder),"mode":request.mode.name(),"quality":request.quality,"quality_label":request.quality_label(),
            "url":request.url,"history_id":"","image_count":0,"retained_count":0,"progress_known":false,"error":"","speed":"","eta":""
        });
        let app = self.clone();
        let cancel = self.0.stop.child_token();
        state.active = Some(cancel.clone());
        state.worker = Some(tokio::spawn(async move {
            let progress = std::sync::Mutex::new(None);
            let (sender, mut receiver) = tokio::sync::watch::channel(Value::Null);
            let update = app.clone();
            let consume = tokio::spawn(async move {
                while receiver.changed().await.is_ok() {
                    let delta = receiver.borrow_and_update().clone();
                    let mut state = update.0.state.lock().await;
                    if state.job["phase"] != "cancelling" {
                        merge(&mut state.job, &delta);
                    }
                }
            });
            let report = |delta: Value| {
                // Merge before coalescing so the last progress sample retains byte counters.
                let mut latest = progress.lock().unwrap();
                let entry = latest.get_or_insert_with(|| json!({}));
                merge(entry, &delta);
                sender.send_replace(entry.clone());
            };
            let result = engine::download(&request, &url, &app.0.client, &cancel, &report).await;
            drop(sender);
            let _ = consume.await;
            app.finish(&request, &cancel, result).await;
        }));
        Ok(json!({"ok":true}))
    }

    async fn finish(
        &self,
        request: &engine::JobRequest,
        cancel: &CancellationToken,
        outcome: Result<Vec<PathBuf>>,
    ) {
        let mut state = self.0.state.lock().await;
        let retained = outcome
            .as_ref()
            .err()
            .and_then(|error| error.downcast_ref::<engine::SavedFiles>())
            .map_or(0, |saved| saved.0.len());
        let delta = match outcome {
            Ok(paths) if !paths.is_empty() => {
                let count = paths.len();
                let title = if request.mode == engine::Mode::Image && count > 1 {
                    format!(
                        "ภาพจาก {} ({count} ภาพ)",
                        state.job["source"].as_str().unwrap_or("media")
                    )
                } else {
                    paths
                        .last()
                        .and_then(|path| path.file_name())
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned()
                };
                let id = Uuid::new_v4().to_string();
                let entry = json!({"id":id,"title":title,"mode":request.mode.name(),"folder":files::display(&request.folder),
                    "source":state.job["source"],"status":"done","quality":request.quality,
                    "quality_label":request.quality_label(),"time":Zoned::now().strftime("%H:%M").to_string()});
                state.history.insert(0, entry);
                state.history.truncate(8);
                json!({"phase":"done","percent":100,"progress_known":true,"history_id":id,"title":title,
                    "detail":"บันทึกไฟล์เรียบร้อยแล้ว","image_count":if request.mode == engine::Mode::Image { count } else { 0 }})
            }
            _ if cancel.is_cancelled() => {
                json!({"phase":"cancelled","detail":"หยุดแล้ว","retained_count":retained,
                    "image_count":if request.mode == engine::Mode::Image { retained } else { 0 }})
            }
            Err(error) => {
                // The saved-file receipt is counted above, not shown. One line per
                // cause lets the interface translate each of them.
                let message = error
                    .chain()
                    .skip(usize::from(error.is::<engine::SavedFiles>()))
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("\n");
                json!({"phase":"error","detail":"ดาวน์โหลดไม่สำเร็จ","retained_count":retained,
                    "image_count":if request.mode == engine::Mode::Image { retained } else { 0 },"error":message})
            }
            Ok(_) => {
                json!({"phase":"error","error":"The media engine returned no supported files."})
            }
        };
        merge(&mut state.job, &delta);
        merge(&mut state.job, &json!({"speed":"","eta":""}));
        state.active = None;
    }

    pub async fn exit_requested(&self) {
        self.0.exit.cancelled().await;
    }

    #[cfg(feature = "desktop")]
    pub async fn theme(&self) -> String {
        let state = self.0.state.lock().await;
        state.preferences["theme"]
            .as_str()
            .unwrap_or("dark")
            .to_owned()
    }

    /// The question to ask before closing, or `None` when no download would be lost.
    #[cfg(any(feature = "desktop", test))]
    pub async fn close_warning(&self) -> Option<String> {
        let state = self.0.state.lock().await;
        state.active.as_ref()?;
        let language = state.preferences["language"].as_str().unwrap_or("th");
        Some(
            self.0
                .translations
                .text(language, "ปิดแอปและหยุดงานนี้หรือไม่?")
                .to_owned(),
        )
    }

    pub async fn shutdown(&self) {
        self.0.stop.cancel();
        let worker = self.0.state.lock().await.worker.take();
        if let Some(worker) = worker {
            let _ = worker.await;
        }
    }

    pub fn request_exit(&self) {
        self.0.exit.cancel();
    }

    pub async fn invoke(&self, method: &str, arguments: Vec<Value>) -> Result<Value> {
        let first = || arguments.first().unwrap_or(&Value::Null);
        match method {
            "translations" => self
                .0
                .translations
                .payload(first().as_str().context("Invalid language")?),
            "snapshot" => {
                // The interface has loaded its scripts and reached the backend.
                if let Some(path) = &self.0.startup_ready {
                    let _ = std::fs::write(path, []);
                }
                Ok(self.snapshot(first().as_str()).await)
            }
            "start_download" => self.start_download(first().clone()).await,
            "cancel_download" => {
                let mut state = self.0.state.lock().await;
                if let Some(active) = &state.active {
                    active.cancel();
                    state.job["phase"] = json!("cancelling");
                    state.job["detail"] = json!("กำลังหยุดดาวน์โหลด");
                }
                Ok(json!({"ok":true}))
            }
            "analyze_url" => {
                engine::metadata(
                    serde_json::from_value(first().clone()).context("Invalid link data")?,
                    &self.0.stop,
                )
                .await
            }
            "save_preferences" => {
                if let Some(folder) = first()["folder"].as_str() {
                    if !files::expand_home(Path::new(folder)).is_dir() {
                        anyhow::bail!("เลือกโฟลเดอร์ปลายทางที่มีอยู่ก่อน");
                    }
                }
                let prefs = files::preferences(first());
                let mut state = self.0.state.lock().await;
                files::save_preferences(&self.0.preferences_path, &prefs)?;
                state.preferences = prefs;
                Ok(json!({"ok":true}))
            }
            "remove_history" => {
                let id = first().as_str().context("History record ID not found")?;
                self.0
                    .state
                    .lock()
                    .await
                    .history
                    .retain(|entry| entry["id"] != id);
                Ok(json!({"ok":true}))
            }
            "open_folder" => {
                let folder = first()
                    .as_str()
                    .filter(|path| !path.is_empty())
                    .context("Choose an existing output folder first")?;
                if !Path::new(folder).is_dir() {
                    anyhow::bail!("ไม่พบโฟลเดอร์นี้");
                }
                open::that_detached(folder)?;
                Ok(json!({"ok":true}))
            }
            "choose_folder" => choose_path(true).await,
            "choose_cookies" => choose_path(false).await,
            "check_app_update" => Ok(self.0.updates.check().await),
            "connect_updates" => Ok(self
                .0
                .updates
                .connect(
                    first().as_str().unwrap_or_default(),
                    arguments.get(1).and_then(Value::as_bool).unwrap_or(false),
                )
                .await),
            "open_update_access" => {
                open::that_detached("https://github.com/settings/personal-access-tokens/new")?;
                Ok(json!({"ok":true}))
            }
            "download_app_update" => Ok(self.0.updates.download().await),
            "cancel_app_update" => Ok(self.0.updates.cancel().await),
            "install_app_update" => {
                let state = self.0.state.lock().await;
                if state.active.is_some() {
                    anyhow::bail!("download_active");
                }
                if self.0.exit.is_cancelled() {
                    anyhow::bail!("update_busy");
                }
                self.0.updates.install().await?;
                self.request_exit();
                Ok(json!({"ok":true}))
            }
            "uninstall_app" => {
                let state = self.0.state.lock().await;
                if state.active.is_some() {
                    anyhow::bail!("download_active");
                }
                if self.0.exit.is_cancelled() || self.0.updates.busy().await {
                    anyhow::bail!("update_busy");
                }
                let installed = self.0.installed.as_ref().context("native_required")?;
                installed.start_uninstall(first().as_bool().unwrap_or(false))?;
                self.request_exit();
                Ok(json!({"ok":true}))
            }
            _ => anyhow::bail!("Unknown NÜVEL Studio operation."),
        }
    }
}

fn update_catalog(catalog: &mut Value, extractors: Option<&str>, modules: Option<&[String]>) {
    let names = extractors.map(|text| {
        text.lines()
            .map(str::to_ascii_lowercase)
            .collect::<std::collections::HashSet<_>>()
    });
    let Some(platforms) = catalog.as_array_mut() else {
        return;
    };
    for platform in platforms {
        let slug = platform["slug"].as_str().unwrap_or("");
        let video_key = match slug {
            "twitch" => "twitch:clips",
            "archive" => "archive.org",
            "snapchat" => "snapchatspotlight",
            "telegram" => "telegram:embed",
            "rednote" => "xiaohongshu",
            "kick" => "kick:clip",
            "odysee" => "lbry",
            "ted" => "tedtalk",
            "medal" => "medaltv",
            "applepodcasts" => "apple:podcasts",
            "wikimediacommons" => "wikimedia.org",
            "ninegag" => "9gag",
            _ => slug,
        };
        let video = if platform["audio_status"] == "unsupported" {
            "unsupported"
        } else if let Some(names) = &names {
            if names.contains(video_key) {
                "supported"
            } else if names.contains(&format!("{video_key} (currently broken)")) {
                "broken"
            } else {
                "missing"
            }
        } else {
            "missing"
        };
        let image_key = match slug {
            "fivehundredpx" => "500px",
            "wikimediacommons" => "wikimedia",
            _ => slug,
        };
        let image = if platform["image_status"] == "unsupported" {
            "unsupported"
        } else if let Some(modules) = modules {
            if modules.iter().any(|module| module == image_key) {
                "supported"
            } else {
                "unsupported"
            }
        } else {
            "missing"
        };
        if platform["video_status"] != "unsupported" {
            platform["video_status"] = json!(video);
        }
        platform["audio_status"] = json!(video);
        platform["image_status"] = json!(image);
        platform["status"] = json!(video);
    }
}

async fn choose_path(directory: bool) -> Result<Value> {
    #[cfg(target_os = "linux")]
    let mut command = {
        let mut command = tokio::process::Command::new("zenity");
        command.arg("--file-selection");
        if directory {
            command.arg("--directory");
        } else {
            command.arg("--file-filter=Cookies | *.txt");
        }
        command
    };
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut command = tokio::process::Command::new("osascript");
        command.args([
            "-e",
            if directory {
                "POSIX path of (choose folder)"
            } else {
                "POSIX path of (choose file)"
            },
        ]);
        command
    };
    #[cfg(windows)]
    let mut command = {
        let picker = if directory {
            "Add-Type -AssemblyName System.Windows.Forms; $p=New-Object Windows.Forms.FolderBrowserDialog; if ($p.ShowDialog() -eq 'OK') { $p.SelectedPath }"
        } else {
            "Add-Type -AssemblyName System.Windows.Forms; $p=New-Object Windows.Forms.OpenFileDialog; $p.Filter='Cookies (*.txt)|*.txt'; if ($p.ShowDialog() -eq 'OK') { $p.FileName }"
        };
        powershell(picker)
    };
    let output = command.output().await.context(if directory {
        "Enter a folder path in the output field"
    } else {
        "Enter the path to cookies.txt in the field"
    })?;
    Ok(json!({"path":chosen_path(&output)}))
}

#[cfg(windows)]
fn powershell(script: &str) -> tokio::process::Command {
    let mut command = tokio::process::Command::new("powershell.exe");
    // Windows PowerShell writes redirected output in the OEM code page, which
    // replaces Thai and other characters with question marks.
    let script =
        format!("[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false; {script}");
    command.args(["-NoProfile", "-STA", "-Command", &script]);
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    command
}

fn chosen_path(output: &std::process::Output) -> String {
    if !output.status.success() {
        return String::new();
    }
    String::from_utf8_lossy(&output.stdout)
        .trim_end_matches(['\r', '\n'])
        .to_owned()
}

fn merge(target: &mut Value, update: &Value) {
    if let (Some(map), Some(values)) = (target.as_object_mut(), update.as_object()) {
        map.extend(
            values
                .iter()
                .map(|(key, value)| (key.clone(), value.clone())),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[tokio::test]
    async fn the_windows_picker_keeps_thai_and_accented_paths() {
        // Built from code points so only the picker's output encoding is tested.
        let output = powershell(
            "'C:\\' + [char]0x0E44 + [char]0x0E17 + [char]0x0E22 + '\\caf' + [char]0xE9",
        )
        .output()
        .await
        .unwrap();
        assert_eq!(chosen_path(&output), "C:\\ไทย\\café");
    }

    #[tokio::test]
    async fn closing_asks_only_while_a_download_is_active() {
        let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
        let app = Studio::new(&ui, None).unwrap();
        assert_eq!(app.close_warning().await, None);
        app.0.state.lock().await.active = Some(CancellationToken::new());
        for (language, question) in [
            ("en", "Close the app and stop this download?"),
            ("th", "ปิดแอปและหยุดงานนี้หรือไม่?"),
        ] {
            app.0.state.lock().await.preferences["language"] = json!(language);
            assert_eq!(app.close_warning().await.as_deref(), Some(question));
        }
    }

    #[test]
    fn ninegag_uses_the_cli_extractor_name() {
        let mut catalog = json!([{"slug":"ninegag","audio_status":"supported","video_status":"supported","image_status":"unsupported"}]);
        update_catalog(&mut catalog, Some("9gag\n"), Some(&[]));
        assert_eq!(catalog[0]["video_status"], "supported");
        assert_eq!(catalog[0]["audio_status"], "supported");
    }
}
