// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX
// A native fixture process: no Python, external sites, or real browser cookies.
use std::io::Write;
use std::path::PathBuf;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--version") {
        println!("fixture-1");
        return;
    }
    if args.iter().any(|arg| arg == "--list-extractors") {
        println!("youtube\n9gag");
        return;
    }
    if args.iter().any(|arg| arg == "--list-modules") {
        println!("instagram\ntwitter");
        return;
    }
    let behavior = std::env::var("NUVEL_FIXTURE_BEHAVIOR").unwrap_or_default();
    if args.last().is_some_and(|arg| arg == "noop") {
        let export = &args[args
            .iter()
            .position(|arg| arg == "--cookies-export")
            .unwrap()
            + 1];
        let browser = &args[args
            .iter()
            .position(|arg| arg == "--cookies-from-browser")
            .unwrap()
            + 1];
        let (_, host) = browser.split_once('/').unwrap();
        std::fs::write(
            export,
            format!(
                "# Netscape HTTP Cookie File\n{host}\tFALSE\t/\tFALSE\t0\tsession\tsynthetic\n"
            ),
        )
        .unwrap();
        return;
    }
    let program = std::env::current_exe().unwrap();
    if program
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .starts_with("ffmpeg")
    {
        if !args.iter().any(|arg| arg == "-vf" || arg == "-movflags") {
            eprintln!("Stream #0:0: Video: h264 (High), yuv420p, 900x500\nStream #0:1: Audio: aac (LC), 48000 Hz");
            std::process::exit(1); // ffmpeg -i with no output normally exits 1.
        }
        if behavior == "resize-error" {
            std::process::exit(1);
        }
        let input = &args[args.iter().position(|arg| arg == "-i").unwrap() + 1];
        std::fs::copy(input, args.last().unwrap()).unwrap();
        return;
    }
    if args.iter().any(|arg| arg == "--dump-single-json") {
        if args.last().unwrap().contains("watch") {
            println!("{{\"title\":\"Fixture clip\",\"formats\":[{{\"ext\":\"mp3\",\"height\":0}},{{\"ext\":\"mp4\",\"height\":720}}]}}");
            return;
        }
        println!("{{\"_type\":\"playlist\",\"title\":\"Fixture list\",\"entries\":[]}}");
        return;
    }
    if behavior == "error-line" {
        eprintln!("WARNING: [fixture] ignored private-warning");
        eprintln!("ERROR: [fixture] clip: Unable to download https://media.example.invalid/x?token=synthetic-secret: HTTP Error 410: Gone");
        std::process::exit(1);
    }
    if behavior == "converting" {
        println!("nuvel-title:\"Fixture \\u0e44\\u0e17\\u0e22\"");
        println!("nuvel-post:started:Merger");
        std::io::stdout().flush().unwrap();
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
    let images = args.iter().any(|arg| arg == "-D");
    let work = if images {
        PathBuf::from(&args[args.iter().position(|arg| arg == "-D").unwrap() + 1])
    } else {
        PathBuf::from(&args[args.iter().position(|arg| arg == "-o").unwrap() + 1])
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_owned()
    };
    std::fs::create_dir_all(&work).unwrap();
    if let Some(index) = args.iter().position(|arg| arg == "--cookies") {
        assert!(!PathBuf::from(&args[index + 1]).starts_with(work.parent().unwrap()));
    }
    if images {
        let image = std::env::var_os("NUVEL_FIXTURE_IMAGE").unwrap();
        std::fs::copy(image, work.join("finished.png")).unwrap();
        std::fs::write(work.join("unfinished.png.part"), b"incomplete").unwrap();
        println!("nuvel-image:{}", work.join("finished.png").display());
        if behavior == "album" {
            std::fs::copy(work.join("finished.png"), work.join("second.png")).unwrap();
            println!("nuvel-image:{}", work.join("second.png").display());
        }
    } else {
        let extension = if args.iter().any(|arg| arg == "-x") {
            "m4a"
        } else {
            "mp4"
        };
        std::fs::write(
            work.join(format!("finished.{extension}")),
            b"complete-media-fixture",
        )
        .unwrap();
        std::fs::write(
            work.join(format!("unfinished.{extension}.part")),
            b"incomplete",
        )
        .unwrap();
        std::fs::write(
            work.join(format!("unfinished.temp.{extension}")),
            b"incomplete",
        )
        .unwrap();
        println!(
            "nuvel-file:{}",
            work.join(format!("finished.{extension}")).display()
        );
        println!("nuvel:{{\"downloaded_bytes\":22,\"total_bytes\":22}}");
    }
    std::io::stdout().flush().unwrap();
    if let Some(path) = std::env::var_os("NUVEL_FIXTURE_READY") {
        std::fs::write(path, b"ready").unwrap();
    }
    if behavior == "cancel" {
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
    if behavior == "partial-error" {
        std::process::exit(1);
    }
}
