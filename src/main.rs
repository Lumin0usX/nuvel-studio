// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

#![cfg_attr(
    all(windows, feature = "desktop", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod animation;
mod app;
mod archive;
mod assets;
mod audit;
mod cookies;
mod credentials;
mod diagnostics;
#[cfg(feature = "desktop")]
mod dialog;
mod engine;
mod engines;
mod files;
mod install;
mod io_limits;
mod line_reader;
mod localization;
mod png_info;
mod source_update;
mod updates;
mod web;

use anyhow::{Context, Result};
use std::path::PathBuf;
use tokio_util::sync::CancellationToken;

fn main() -> Result<()> {
    let arguments: Vec<_> = std::env::args_os().collect();
    match arguments.get(1).and_then(|value| value.to_str()) {
        Some("--stage-engines") => {
            crate::engines::stage(&PathBuf::from(
                arguments
                    .get(2)
                    .context("Specify an engine destination folder.")?,
            ))?;
            return Ok(());
        }
        Some("--check-assets") | Some("--generate-fonts") => {
            let ui = arguments
                .get(2)
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui"));
            return assets::check(&ui, arguments[1] == "--generate-fonts");
        }
        Some("--audit-repository") => {
            let project = arguments
                .get(2)
                .map(PathBuf::from)
                .unwrap_or(std::env::current_dir()?);
            let output = arguments
                .windows(2)
                .find(|pair| pair[0] == "--output")
                .map(|pair| PathBuf::from(&pair[1]));
            return audit::run(
                &project,
                output.as_deref(),
                arguments.iter().any(|arg| arg == "--strict"),
            );
        }
        Some("--update-source") => {
            let root = arguments
                .get(2)
                .map(PathBuf::from)
                .context("Specify the source checkout.")?;
            let check = arguments.iter().any(|arg| arg == "--check");
            source_update::update(&root, check)?;
            if !check && arguments.iter().any(|arg| arg == "--build") {
                source_update::build(&root)?;
            }
            return Ok(());
        }
        Some("--uninstall") => {
            return install::Installed::current()
                .context("This executable has no installed package.")?
                .start_uninstall(false)
        }
        Some("--seal-install") => {
            return install::seal(&PathBuf::from(
                arguments
                    .get(2)
                    .context("Specify a packaged application folder.")?,
            ))
        }
        Some("--archive-install") => {
            let root = PathBuf::from(
                arguments
                    .get(2)
                    .context("Specify the packaged application.")?,
            );
            let output = PathBuf::from(
                arguments
                    .get(3)
                    .context("Specify the archive output directory.")?,
            );
            return install::archive(&root, &output);
        }
        Some("--make-update-manifest") => {
            let output = PathBuf::from(
                arguments
                    .get(2)
                    .context("Specify the directory containing Rust update ZIPs.")?,
            );
            return install::make_update_manifest(&output);
        }
        Some("--verify-install") => return install::verify_current(),
        Some("--apply-maintenance") => {
            let result = install::apply(&PathBuf::from(
                arguments.get(2).context("Missing maintenance plan.")?,
            ));
            // The app has already closed, so nothing else can report this.
            #[cfg(feature = "desktop")]
            if let Err(error) = &result {
                let causes: Vec<_> = error.chain().map(ToString::to_string).collect();
                dialog::error(&format!(
                    "NÜVEL Studio could not finish updating or uninstalling.\n\n{}",
                    causes.join("\n")
                ));
            }
            return result;
        }
        _ => {}
    }
    let result = launch();
    #[cfg(feature = "desktop")]
    if let Err(error) = &result {
        // The update helper reports its own failure after restoring the old app.
        let native = std::env::var_os(install::STARTUP_READY).is_none()
            && !arguments
                .iter()
                .any(|arg| arg == "--version" || arg == "--no-open" || arg == "--browser");
        if native {
            report_startup_failure(error);
        }
    }
    result
}

/// A windowed build has no console, so an unreported failure looks like nothing happened.
#[cfg(feature = "desktop")]
fn report_startup_failure(error: &anyhow::Error) {
    let details = format!(
        "{} NÜVEL Studio {}\n{error:?}\n",
        jiff::Zoned::now(),
        env!("CARGO_PKG_VERSION")
    );
    let saved = files::data_path(files::STARTUP_LOG).and_then(|path| {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(&path, details)?;
        Ok(path)
    });
    let log = match saved {
        Ok(path) => format!("Log: {}", path.display()),
        Err(_) => "The startup log could not be created.".into(),
    };
    dialog::error(&format!(
        "NÜVEL Studio could not start.\n\n{error}\n\n{log}"
    ));
}

fn launch() -> Result<()> {
    let installed = install::Installed::current();
    let _installation_lock = installed
        .as_ref()
        .map(install::Installed::lock_running)
        .transpose()?;

    if std::env::args().any(|arg| arg == "--version") {
        println!("NÜVEL Studio {} (Rust)", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let no_open = std::env::args().any(|arg| arg == "--no-open");
    let browser = std::env::args().any(|arg| arg == "--browser");
    let runtime = tokio::runtime::Runtime::new()?;
    let ui = std::env::var_os("NUVEL_UI_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let exe = std::env::current_exe().ok();
            let parent = exe.as_deref().and_then(std::path::Path::parent);
            parent
                .into_iter()
                .flat_map(|folder| [folder.join("ui"), folder.join("../Resources/ui")])
                .find(|folder| folder.join("index.html").is_file())
                .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui"))
        });
    let app = app::Studio::new(&ui, installed)?;
    let stop = CancellationToken::new();
    let (address, server) = runtime.block_on(web::start(app.clone(), ui.clone(), stop.clone()))?;
    if no_open {
        println!("{address}");
    }
    #[cfg(feature = "desktop")]
    if !no_open && !browser {
        return native_window(&address, app, runtime.handle().clone());
    }
    #[cfg(target_os = "linux")]
    if !no_open && !browser {
        if let Some(qml) = std::env::var_os("NUVEL_QML") {
            let private = tempfile::tempdir()?;
            let template = std::fs::read_to_string(ui.join("window.qml"))?;
            anyhow::ensure!(
                template.contains("\"__NUVEL_LOCAL_ADDRESS__\""),
                "The Qt window template is incomplete."
            );
            let path = private.path().join("window.qml");
            let contents = template.replace(
                "\"__NUVEL_LOCAL_ADDRESS__\"",
                &serde_json::to_string(&address)?,
            );
            std::fs::write(&path, contents)?;
            return runtime.block_on(async {
                let mut window = tokio::process::Command::new(qml)
                    .arg(&path)
                    .kill_on_drop(true)
                    .spawn()
                    .context("Could not open the Qt WebEngine window")?;
                let status = tokio::select! {
                    result = window.wait() => Some(result),
                    _ = tokio::signal::ctrl_c() => None,
                    _ = app.exit_requested() => None,
                };
                app.shutdown().await;
                stop.cancel();
                server.await??;
                if let Some(status) = status {
                    anyhow::ensure!(
                        status?.success(),
                        "The Qt WebEngine window closed with an error."
                    );
                }
                Ok(())
            });
        }
    }
    let _browser_entry = if !no_open && (browser || !cfg!(feature = "desktop")) {
        Some(launch_browser(&address).context("Could not open the NÜVEL Studio interface")?)
    } else {
        None
    };
    runtime.block_on(async {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {},
            _ = app.exit_requested() => {},
        }
        app.shutdown().await;
        stop.cancel();
        server.await??;
        Ok(())
    })
}

fn launch_browser(address: &str) -> Result<tempfile::TempDir> {
    let private = tempfile::tempdir()?;
    let entry = private.path().join("nuvel-studio.html");
    std::fs::write(
        &entry,
        format!(r#"<!doctype html><meta http-equiv="refresh" content="0; url={address}">"#),
    )?;
    if let Some(browser) = std::env::var_os("NUVEL_BROWSER") {
        std::process::Command::new(browser).arg(&entry).spawn()?;
    } else {
        open::that_detached(&entry)?;
    }
    Ok(private)
}

#[cfg(feature = "desktop")]
fn native_window(address: &str, app: app::Studio, handle: tokio::runtime::Handle) -> Result<()> {
    use std::sync::atomic::Ordering;
    use tao::dpi::LogicalSize;
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoop};
    use tao::window::WindowBuilder;

    // WebView2 otherwise stores its profile beside the executable, and those
    // extra files make the sealed installation refuse updates and removal.
    let data = if cfg!(windows) {
        Some(files::data_path(files::WEBVIEW_FOLDER)?)
    } else {
        None
    };
    let mut context = wry::WebContext::new(data);

    let events = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("NÜVEL Studio")
        .with_inner_size(LogicalSize::new(1240, 780))
        .with_min_inner_size(LogicalSize::new(780, 640));
    #[cfg(windows)]
    let window = {
        use tao::platform::windows::{IconExtWindows, WindowBuilderExtWindows};
        use tao::window::Icon;
        // build.rs embeds the icon as resource 1.
        let icon = |size| Icon::from_resource(1, Some(tao::dpi::PhysicalSize::new(size, size)));
        window
            .with_window_icon(icon(32).ok())
            .with_taskbar_icon(icon(256).ok())
    };
    let window = window.build(&events)?;
    let light = match handle.block_on(app.theme()).as_str() {
        "light" => true,
        "system" => window.theme() == tao::window::Theme::Light,
        _ => false,
    };
    let origin = address.split('#').next().unwrap_or(address).to_owned();
    let builder = wry::WebViewBuilder::new_with_web_context(&mut context)
        .with_url(address)
        // Match --canvas in studio.css, so the window does not flash white first.
        .with_background_color(if light {
            (0xf2, 0xf3, 0xf6, 0xff)
        } else {
            (0x0d, 0x10, 0x16, 0xff)
        })
        .with_navigation_handler(move |url| url.starts_with(&origin));
    #[cfg(target_os = "linux")]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        builder.build_gtk(
            window
                .default_vbox()
                .context("The GTK layout is unavailable")?,
        )?
    };
    #[cfg(not(target_os = "linux"))]
    let webview = builder.build(&window)?;
    let proxy = events.create_proxy();
    let exit = app.clone();
    handle.spawn(async move {
        exit.exit_requested().await;
        let _ = proxy.send_event(());
    });
    #[cfg(windows)]
    let owner = tao::platform::windows::WindowExtWindows::hwnd(&window);
    #[cfg(not(windows))]
    let owner = 0;
    let asking = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    events.run(move |event, _, flow| {
        let _keep_alive = (&window, &webview);
        *flow = ControlFlow::Wait;
        let close = match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => match handle.block_on(app.close_warning()) {
                None => true,
                Some(question) => {
                    if !asking.swap(true, Ordering::SeqCst) {
                        // Ask on another thread so progress keeps updating.
                        let (app, asking) = (app.clone(), asking.clone());
                        std::thread::spawn(move || {
                            if dialog::confirm(owner, &question) {
                                app.request_exit();
                            }
                            asking.store(false, Ordering::SeqCst);
                        });
                    }
                    false
                }
            },
            Event::UserEvent(()) => true,
            _ => false,
        };
        if close {
            handle.block_on(app.shutdown());
            *flow = ControlFlow::Exit;
        }
    });
}
