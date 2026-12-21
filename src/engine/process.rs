// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

use anyhow::{bail, Context, Result};
use std::ffi::OsString;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio_util::sync::CancellationToken;

pub fn tool(program: &str) -> OsString {
    crate::engines::resolve(program)
}

pub(super) fn engine_process(program: &str) -> Command {
    let mut command = Command::new(tool(program));
    command.kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    command
}

pub async fn engine_output(program: &str, args: &[&str]) -> Option<String> {
    let mut command = engine_process(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(unix)]
    command.process_group(0);
    let mut child = command.spawn().ok()?;
    let process_id = child.id();
    let stdout = child.stdout.take()?;
    let result = tokio::time::timeout(Duration::from_secs(8), async {
        let mut bytes = Vec::new();
        stdout
            .take(4 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)
            .await?;
        if bytes.len() > 4 * 1024 * 1024 {
            return Err(std::io::Error::other("Engine output exceeded the limit."));
        }
        let status = child.wait().await?;
        Ok((status, bytes))
    })
    .await;
    match result {
        Ok(Ok((status, bytes))) if status.success() => {
            Some(String::from_utf8_lossy(&bytes).trim().to_owned())
        }
        _ => {
            stop_group(process_id).await;
            let _ = child.kill().await;
            None
        }
    }
}
pub(super) async fn run_engine(
    command: Command,
    cancel: &CancellationToken,
    line: impl FnMut(&str) + Send,
) -> Result<()> {
    run_engine_with_limit(command, cancel, 64 * 1024, line).await
}

pub(super) async fn run_engine_with_limit(
    command: Command,
    cancel: &CancellationToken,
    line_limit: usize,
    line: impl FnMut(&str) + Send,
) -> Result<()> {
    run_engine_options(command, cancel, line_limit, None, line).await
}

pub(super) async fn run_engine_with_timeout(
    command: Command,
    cancel: &CancellationToken,
    timeout: Duration,
    line: impl FnMut(&str) + Send,
) -> Result<()> {
    run_engine_options(command, cancel, 64 * 1024, Some(timeout), line).await
}

async fn run_engine_options(
    mut command: Command,
    cancel: &CancellationToken,
    line_limit: usize,
    timeout: Option<Duration>,
    mut line: impl FnMut(&str) + Send,
) -> Result<()> {
    cancel_check(cancel)?;
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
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
    let process_id = child.id();
    let stdout = child
        .stdout
        .take()
        .context("The media engine progress pipe was unavailable.")?;
    let mut stderr = child
        .stderr
        .take()
        .context("The media engine diagnostic pipe was unavailable.")?;
    let mut diagnostics = tokio::spawn(async move {
        let mut retained = Vec::new();
        let mut block = [0; 4096];
        while let Ok(count) = stderr.read(&mut block).await {
            if count == 0 {
                break;
            }
            let keep = count.min(8192usize.saturating_sub(retained.len()));
            retained.extend_from_slice(&block[..keep]);
        }
        retained
    });
    let mut lines = BufReader::new(stdout);
    let read_status = async {
        while let Some(text) = crate::line_reader::read_line(&mut lines, line_limit).await? {
            line(&text);
        }
        child.wait().await
    };
    let result = tokio::select! {
        biased;
        _ = cancel.cancelled() => None,
        _ = async { match timeout {
            Some(duration) => tokio::time::sleep(duration).await,
            None => std::future::pending::<()>().await,
        }} => Some(Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "Media conversion timed out."))),
        status = read_status => Some(status),
    };
    if !matches!(&result, Some(Ok(status)) if status.success()) {
        stop_group(process_id).await;
        let _ = child.kill().await;
    }
    if result.is_none() {
        // A completed-file marker may already be buffered when cancellation
        // wins the select. Retain those receipts after stopping the engine.
        let _ = tokio::time::timeout(Duration::from_millis(250), async {
            while let Some(text) = crate::line_reader::read_line(&mut lines, line_limit).await? {
                line(&text);
            }
            Ok::<_, std::io::Error>(())
        })
        .await;
    }
    // A descendant may inherit stderr after its parent has exited. Do not let
    // that pipe keep the job alive indefinitely.
    let output = match tokio::time::timeout(Duration::from_secs(1), &mut diagnostics).await {
        Ok(result) => result.unwrap_or_default(),
        Err(_) => {
            diagnostics.abort();
            stop_group(process_id).await;
            Vec::new()
        }
    };
    match result {
        Some(Ok(status)) if status.success() => Ok(()),
        Some(Ok(_)) => bail!("{program}: {}", crate::diagnostics::hint(&output)),
        Some(Err(error)) => Err(error.into()),
        None => bail!("Download cancelled"),
    }
}

pub(super) async fn stop_process(child: &mut Child) {
    stop_group(child.id()).await;
    let _ = child.kill().await;
}

async fn stop_group(process_id: Option<u32>) {
    if let Some(id) = process_id {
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
}

pub(super) fn cancel_check(cancel: &CancellationToken) -> Result<()> {
    if cancel.is_cancelled() {
        bail!("Download cancelled");
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn shell(script: &str) -> Command {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]);
        command
    }

    #[tokio::test]
    async fn progress_lines_and_exit_failures_remain_actionable() {
        let mut lines = Vec::new();
        run_engine(
            shell("printf 'first\\r\\nsecond'"),
            &CancellationToken::new(),
            |line| lines.push(line.to_owned()),
        )
        .await
        .unwrap();
        assert_eq!(lines, ["first", "second"]);
        let error = run_engine(
            shell("printf 'private-secret' >&2; exit 1"),
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap_err();
        assert!(!error.to_string().contains("private-secret"));
    }

    #[tokio::test]
    async fn unterminated_stdout_cannot_grow_without_a_limit() {
        let result = tokio::time::timeout(
            Duration::from_secs(3),
            run_engine_with_limit(
                shell("printf '123456789'; sleep 20"),
                &CancellationToken::new(),
                8,
                |_| {},
            ),
        )
        .await
        .expect("oversized stdout must stop the process promptly");
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn cancellation_and_conversion_timeouts_stop_children() {
        let cancel = CancellationToken::new();
        let trigger = cancel.clone();
        let (result, _) =
            tokio::join!(run_engine(shell("sleep 20"), &cancel, |_| {}), async move {
                tokio::time::sleep(Duration::from_millis(30)).await;
                trigger.cancel();
            });
        assert!(result.unwrap_err().to_string().contains("cancelled"));
        let error = run_engine_with_timeout(
            shell("sleep 20"),
            &CancellationToken::new(),
            Duration::from_millis(30),
            |_| {},
        )
        .await
        .unwrap_err();
        assert!(error.to_string().contains("timed out"));
    }

    #[tokio::test]
    async fn version_and_catalog_capture_have_a_total_output_limit() {
        assert_eq!(
            engine_output("sh", &["-c", "printf fixture"])
                .await
                .as_deref(),
            Some("fixture")
        );
        assert!(engine_output("sh", &["-c", "head -c 4194305 /dev/zero"])
            .await
            .is_none());
    }
}
