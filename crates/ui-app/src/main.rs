#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod anim;
mod app;
mod art_cache;
mod demo;
mod easel;
mod icons;
mod install;
mod kit;
mod media;
mod progress_bar;
mod recorder;
mod single_instance;
mod style_files;
mod tale;
mod theme;
mod tray;
mod updater;
mod views;

use std::path::PathBuf;
use std::sync::Arc;

use audio_engine::AudioEngineHandle;
use raw_window_handle::HasWindowHandle;
use ytm_api::YtmClient;
use tracing_subscriber::EnvFilter;
use ytm_core::StreamResolver;

use crate::app::{CliOptions, YtMusicApp};
use crate::demo::{DemoCover, DemoView};
use crate::progress_bar::ProgressGenre;
use crate::single_instance::{AcquireOutcome, SingleInstanceGuard};
use crate::theme::SceneResolution;

#[allow(clippy::large_enum_variant)] // There is only ever one of them.
enum ParseOutcome {
    Run(CliOptions),
    Install,
    Uninstall,
    Version,
    Help,
}

fn parse_demo_scale(val: &str) -> Result<f32, String> {
    let parsed: f32 = val.trim().parse().map_err(|_| {
        format!("invalid --demo-scale '{val}'; expected a number between 0.85 and 1.50 (e.g. 1.25)")
    })?;
    if !parsed.is_finite() || parsed <= 0.0 {
        return Err(format!(
            "invalid --demo-scale '{val}'; expected a finite positive number between 0.85 and 1.50"
        ));
    }
    Ok(theme::clamp_ui_scale(parsed))
}

fn parse_cli_args<I>(args: I) -> Result<ParseOutcome, String>
where
    I: IntoIterator<Item = String>,
{
    let mut iter = args.into_iter().skip(1);
    let mut opts = CliOptions::default();

    while let Some(arg) = iter.next() {
        if arg == "--help" || arg == "-h" {
            return Ok(ParseOutcome::Help);
        } else if arg == "--version" || arg == "-V" {
            return Ok(ParseOutcome::Version);
        } else if arg == "--install" {
            return Ok(ParseOutcome::Install);
        } else if arg == "--uninstall" {
            return Ok(ParseOutcome::Uninstall);
        } else if arg == "--demo-scrub-hover" {
            opts.demo_scrub_hover = true;
        } else if arg == "--demo-reactive" {
            opts.demo_reactive = true;
        } else if arg == "--screenshot" {
            let path = iter
                .next()
                .ok_or_else(|| "missing <path> after --screenshot".to_owned())?;
            opts.screenshot = Some(PathBuf::from(path));
        } else if let Some(path) = arg.strip_prefix("--screenshot=") {
            if path.is_empty() {
                return Err("missing <path> in --screenshot=<path>".to_owned());
            }
            opts.screenshot = Some(PathBuf::from(path));
        } else if arg == "--demo-view" {
            let val = iter
                .next()
                .ok_or_else(|| "missing view name after --demo-view".to_owned())?;
            let view = DemoView::parse(&val).ok_or_else(|| {
                format!(
                    "unknown --demo-view '{val}'; expected home, explore, liked, playlists, playlist, guest, search, karaoke, artwork, watch, watch-idle, styles, artist, auth, welcome, queue, lyrics-panel, settings, settings-<sound|app|account|keys|about>, or bars"
                )
            })?;
            opts.demo_view = Some(view);
        } else if let Some(val) = arg.strip_prefix("--demo-view=") {
            let view = DemoView::parse(val).ok_or_else(|| {
                format!(
                    "unknown --demo-view '{val}'; expected home, explore, liked, playlists, playlist, guest, search, karaoke, artwork, watch, watch-idle, styles, artist, auth, welcome, queue, lyrics-panel, settings, settings-<sound|app|account|keys|about>, or bars"
                )
            })?;
            opts.demo_view = Some(view);
        } else if arg == "--demo-cover" {
            let val = iter
                .next()
                .ok_or_else(|| "missing cover palette name after --demo-cover".to_owned())?;
            let cover = DemoCover::parse(&val).ok_or_else(|| {
                format!(
                    "unknown --demo-cover '{val}'; expected indigo, emerald, amber, crimson, magenta, cyan, teal, violet, black, or silver"
                )
            })?;
            opts.demo_cover = Some(cover);
        } else if let Some(val) = arg.strip_prefix("--demo-cover=") {
            let cover = DemoCover::parse(val).ok_or_else(|| {
                format!(
                    "unknown --demo-cover '{val}'; expected indigo, emerald, amber, crimson, magenta, cyan, teal, violet, black, or silver"
                )
            })?;
            opts.demo_cover = Some(cover);
        } else if arg == "--demo-scale" {
            let val = iter
                .next()
                .ok_or_else(|| "missing scale factor after --demo-scale".to_owned())?;
            opts.demo_scale = Some(parse_demo_scale(&val)?);
        } else if let Some(val) = arg.strip_prefix("--demo-scale=") {
            opts.demo_scale = Some(parse_demo_scale(val)?);
        } else if let Some(name @ ("--demo-record" | "--demo-audio" | "--demo-from" | "--demo-to" | "--demo-seek" | "--demo-seed" | "--demo-fps" | "--demo-size" | "--demo-resolution" | "--demo-update" | "--demo-live")) =
            Some(arg.split('=').next().unwrap_or_default())
        {
            let val = match arg.split_once('=') {
                Some((_, v)) => v.to_owned(),
                None => iter.next().ok_or_else(|| format!("missing value after {name}"))?,
            };
            let number = || {
                val.parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite() && *v >= 0.0)
                    .ok_or_else(|| format!("invalid {name} '{val}'; expected a positive number"))
            };
            // The size also works for screenshots, so it does not ask for a recording.
            if name == "--demo-size" {
                let (w, h) = val
                    .split_once('x')
                    .and_then(|(w, h)| Some((w.parse::<u16>().ok()?, h.parse::<u16>().ok()?)))
                    .ok_or_else(|| format!("invalid --demo-size '{val}'; expected e.g. 1920x1080"))?;
                opts.demo_size = Some([f32::from(w), f32::from(h)]);
                continue;
            }
            if name == "--demo-resolution" {
                let known = SceneResolution::ALL.iter().copied().find(|r| r.display_name().eq_ignore_ascii_case(&val));
                opts.demo_resolution = Some(known.ok_or_else(|| format!("invalid --demo-resolution '{val}'; expected e.g. 720p"))?);
                continue;
            }
            if name == "--demo-update" {
                opts.demo_update = Some(val);
                continue;
            }
            if name == "--demo-live" {
                opts.demo_live = Some(val);
                continue;
            }
            let rec = opts.record.get_or_insert_with(Default::default);
            match name {
                "--demo-record" => rec.out = PathBuf::from(&val),
                "--demo-audio" => rec.audio = PathBuf::from(&val),
                "--demo-from" => rec.from_secs = number()?,
                "--demo-to" => rec.to_secs = Some(number()?),
                "--demo-seek" => rec.seek = Some(number()?),
                "--demo-seed" => rec.seed = number()?.fract(),
                _ => rec.fps = Some(number()?),
            }
        } else if arg == "--demo-progress" {
            let val = iter
                .next()
                .ok_or_else(|| "missing style after --demo-progress".to_owned())?;
            let genre = ProgressGenre::parse_cli(&val).ok_or_else(|| {
                format!(
                    "unknown --demo-progress '{val}'; expected {}", progress_bar::CLI_NAMES
                )
            })?;
            opts.demo_progress = Some(genre);
        } else if let Some(val) = arg.strip_prefix("--demo-progress=") {
            let genre = ProgressGenre::parse_cli(val).ok_or_else(|| {
                format!(
                    "unknown --demo-progress '{val}'; expected {}", progress_bar::CLI_NAMES
                )
            })?;
            opts.demo_progress = Some(genre);
        } else {
            return Err(format!("unknown argument '{arg}' (use --help for usage)"));
        }
    }

    if let Some(rec) = &opts.record {
        if rec.out.as_os_str().is_empty() || rec.audio.as_os_str().is_empty() {
            return Err("--demo-record <video.mp4> and --demo-audio <song.wav> belong together".to_owned());
        }
        opts.demo_view.get_or_insert(DemoView::Artwork);
    }

    Ok(ParseOutcome::Run(opts))
}

fn print_usage() {
    println!(
        "Resona v{}, a player for YouTube Music\n\n\
         USAGE:\n\
         \tresona [OPTIONS]\n\n\
         OPTIONS:\n\
         \t--install                                                  Install desktop entry, icons & shortcuts\n\
         \t--uninstall                                                Remove desktop entry, icons & shortcuts\n\
         \t--screenshot <path>                                        Render, save PNG screenshot, and exit\n\
         \t--demo-view <home|explore|liked|playlists|playlist|guest|search|karaoke|artwork|watch|watch-idle|styles|artist|auth|welcome|queue|lyrics-panel|settings|bars>\n\
         \t                                                           Seed deterministic demo data for UI preview\n\
         \t--demo-cover <indigo|emerald|amber|crimson|magenta|cyan|teal|violet|black|silver>\n\
         \t                                                           Override active demo album cover color\n\
         \t--demo-scrub-hover                                         Force scrub-bar hover preview for screenshots\n\
         \t--demo-reactive                                            Preview with music-reactive visuals switched on\n\
         \t--demo-update <version>                                    Preview with this update waiting\n\
         \t--demo-resolution <540p|720p|1080p|1440p|full>             Pixels of the full-screen scenes in previews\n\
         \t--demo-live <home|explore|liked|playlists|search=…|artist=…|list=…>\n\
         \t                                                           Screenshot of a real page instead of demo data\n\
         \t--demo-size <WxH>                                          Window size for screenshots and videos\n\
         \t--demo-scale <0.85..1.50>                                  Override UI scale factor for screenshots & previews\n\
         \t--demo-progress <{}>\n\
         \t                                                           Which animated progress bar and story to preview\n\
         \t--demo-record <video.mp4> --demo-audio <song.wav>          Render the artwork view for a song into a video (needs ffmpeg)\n\
         \t--demo-from <s> --demo-to <s> --demo-fps <n>\n\
         \t                                                           Part and frame rate of that video\n\
         \t--demo-seek <0..1>                                         Where in a longer song that video pretends to start\n\
         \t--demo-seed <0..1>                                         Which of the many stories, and which bar, that video shows\n\
         \t-V, --version                                              Print version information\n\
         \t-h, --help                                                 Print this help message",
        updater::CURRENT_VERSION,
        progress_bar::CLI_NAMES
    );
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The version before this one is about to close, and the files of the styles may still be in it.
    let predecessor = updater::open_predecessor();
    let cli = match parse_cli_args(std::env::args()) {
        Ok(ParseOutcome::Run(opts)) => opts,
        Ok(ParseOutcome::Install) => match install::install_app() {
            Ok(msg) => {
                println!("{msg}");
                return Ok(());
            }
            Err(err) => {
                eprintln!("install error: {err}");
                std::process::exit(1);
            }
        },
        Ok(ParseOutcome::Uninstall) => match install::uninstall_app() {
            Ok(msg) => {
                println!("{msg}");
                return Ok(());
            }
            Err(err) => {
                eprintln!("uninstall error: {err}");
                std::process::exit(1);
            }
        },
        Ok(ParseOutcome::Version) => {
            println!("Resona v{}", updater::CURRENT_VERSION);
            return Ok(());
        }
        Ok(ParseOutcome::Help) => {
            print_usage();
            return Ok(());
        }
        Err(err) => {
            eprintln!("error: {err}");
            std::process::exit(2);
        }
    };

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,winit=warn,eframe=warn,egui_glow=warn"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let is_ephemeral = cli.screenshot.is_some() || cli.demo_view.is_some();

    // Acquire single-instance guard BEFORE creating any window, tray icon, or Tokio runtime.
    // CLI/ephemeral modes (--help, --version, --install, --uninstall, --screenshot, --demo-view)
    // bypass single-instance so tests and desktop integration work alongside a live Resona app.
    let single_instance = if single_instance::should_enforce_for_cli(
        cli.screenshot.is_some(),
        cli.demo_view.is_some(),
    ) {
        match single_instance::acquire() {
            AcquireOutcome::Primary(guard) => guard,
            AcquireOutcome::SecondaryNotified => return Ok(()),
        }
    } else {
        SingleInstanceGuard::disabled()
    };

    // Compact 2-worker Tokio runtime for minimal idle footprint during gaming.
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("resona-async")
        .enable_all()
        .build()?;
    let rt_handle = rt.handle().clone();
    if !is_ephemeral {
        style_files::start(rt_handle.clone(), predecessor);
    }

    let viewport = egui::ViewportBuilder::default()
        .with_title("Resona")
        .with_app_id("resona")
        .with_inner_size(cli.demo_size.unwrap_or([1280.0, 760.0]))
        .with_min_inner_size(cli.demo_size.map_or([960.0, 620.0], |[w, h]| [w.min(960.0), h.min(620.0)]))
        .with_icon(theme::load_app_icon());

    let native_options = eframe::NativeOptions {
        viewport,
        persist_window: !is_ephemeral,
        ..Default::default()
    };

    eframe::run_native(
        "Resona",
        native_options,
        Box::new(move |cc| {
            theme::configure_context(&cc.egui_ctx);
            style_files::watch(&cc.egui_ctx);

            let window_handle = cc.window_handle().ok().map(|h| h.as_raw());
            let client = Arc::new(YtmClient::new()?);
            let resolver: Arc<dyn StreamResolver> = client.clone();
            let (engine, snapshot_rx, event_rx) =
                AudioEngineHandle::spawn(rt_handle.clone(), resolver, window_handle)?;

            Ok(Box::new(YtMusicApp::new(
                &cc.egui_ctx,
                rt_handle,
                client,
                engine,
                snapshot_rx,
                event_rx,
                window_handle,
                single_instance,
                cli,
            )))
        }),
    )
    .map_err(|err| -> Box<dyn std::error::Error> { err.to_string().into() })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_screenshot_demo_view_and_cover() {
        let out = parse_cli_args([
            "resona".into(),
            "--screenshot".into(),
            "/tmp/out.png".into(),
            "--demo-view".into(),
            "artist".into(),
            "--demo-cover".into(),
            "black".into(),
            "--demo-scrub-hover".into(),
        ])
        .expect("parse args");

        match out {
            ParseOutcome::Run(opts) => {
                assert_eq!(opts.screenshot, Some(PathBuf::from("/tmp/out.png")));
                assert_eq!(opts.demo_view, Some(DemoView::Artist));
                assert_eq!(opts.demo_cover, Some(DemoCover::Black));
                assert!(opts.demo_scrub_hover);
            }
            _ => panic!("unexpected outcome"),
        }
    }

    #[test]
    fn parses_equals_syntax_install_flags_and_rejects_invalid_demo_view() {
        let out = parse_cli_args([
            "resona".into(),
            "--demo-view=queue".into(),
            "--demo-cover=silver".into(),
            "--screenshot=/tmp/a.png".into(),
        ])
        .expect("parse = syntax");
        match out {
            ParseOutcome::Run(opts) => {
                assert_eq!(opts.demo_view, Some(DemoView::Queue));
                assert_eq!(opts.demo_cover, Some(DemoCover::Silver));
                assert_eq!(opts.screenshot, Some(PathBuf::from("/tmp/a.png")));
                assert!(!opts.demo_scrub_hover);
            }
            _ => panic!("unexpected outcome"),
        }

        assert!(matches!(
            parse_cli_args(["resona".into(), "--install".into()]).expect("parse install"),
            ParseOutcome::Install
        ));
        assert!(matches!(
            parse_cli_args(["resona".into(), "--uninstall".into()]).expect("parse uninstall"),
            ParseOutcome::Uninstall
        ));
        assert!(matches!(
            parse_cli_args(["resona".into(), "--version".into()]).expect("parse version"),
            ParseOutcome::Version
        ));
        assert!(matches!(
            parse_cli_args(["resona".into(), "-V".into()]).expect("parse -V"),
            ParseOutcome::Version
        ));
        assert!(
            parse_cli_args(["resona".into(), "--demo-view".into(), "bogus".into()]).is_err()
        );
        assert!(
            parse_cli_args(["resona".into(), "--demo-cover".into(), "neon".into()]).is_err()
        );

        let settings_out = parse_cli_args([
            "resona".into(),
            "--demo-view".into(),
            "settings".into(),
            "--demo-scale".into(),
            "1.25".into(),
        ])
        .expect("parse settings demo view with scale");
        assert!(matches!(
            settings_out,
            ParseOutcome::Run(opts)
                if opts.demo_view == Some(DemoView::Settings)
                    && opts.demo_scale.is_some_and(|s| (s - 1.25).abs() < 1e-6)
        ));

        let eq_scale = parse_cli_args(["resona".into(), "--demo-scale=2.5".into()])
            .expect("parse = demo scale clamps high values");
        assert!(matches!(
            eq_scale,
            ParseOutcome::Run(opts)
                if opts.demo_scale.is_some_and(|s| (s - theme::UI_SCALE_MAX).abs() < 1e-6)
        ));
        assert!(parse_cli_args(["resona".into(), "--demo-scale".into(), "abc".into()]).is_err());
        assert!(parse_cli_args(["resona".into(), "--demo-scale".into(), "NaN".into()]).is_err());
        assert!(parse_cli_args(["resona".into(), "--demo-scale".into(), "0".into()]).is_err());
    }
}
