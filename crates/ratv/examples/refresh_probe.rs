//! Checks which requests make the device send its current state again on an
//! open connection. Reads commands from stdin, one per line, and prints what
//! the device sends, with the time since start.
//!
//! ```text
//! cargo run --example refresh_probe --features companion,mrp,discovery -- <credentials file> <ip>
//! ```
//!
//! Commands:
//!
//! - `state`: print the stored values
//! - `interest`: register the `_iMC` and `MediaControlStatus` events again
//! - `reinterest`: remove interest in these events, then register it again
//! - `cnp`: Companion now playing fetch
//! - `actions`: Companion supported actions fetch
//! - `queue`: MRP playback queue request
//! - `mrp_refresh`: `mrp::Client::refresh`
//! - `refresh`: `AppleTv::refresh`
//! - `play`, `pause`, `toggle` (MRP `TogglePlayPause`), `key` (press of the Play/Pause key),
//!   `home`, `launch <bundle id>`: change the state on the same connection. A second process with
//!   the same credentials makes the device close the Companion connection of this one.
//! - `pp`: `AppleTv::play_pause`. Set `PLAY_PAUSE_KEY=1` to connect with
//!   `ClientOptions::play_pause_key_when_nothing_plays` on.
//! - `off`, `on`, `wake`, `power`: `turn_off`, `turn_on` (in a task), a press of the Wake key, and
//!   the last known power state
//! - `all`: `interest`, `cnp`, `actions` and `queue`
//! - `mark <text>`: print a mark
//! - `quit`
//!
//! The other commands only read state. Set `RUST_LOG=ratv=trace` to log messages.

#[path = "common/credentials.rs"]
mod credentials;
#[path = "common/host.rs"]
mod host;

use std::net::SocketAddr;

use ratv::companion::Event;
use ratv::discovery::{ScanOptions, scan};
use ratv::mrp::Command;
use ratv::{AppleTv, ClientOptions, Endpoints, Key};
use ratv_companion::message::{FetchSupportedActions, Interest, event};
use ratv_companion::now_playing::FetchNowPlaying;
use ratv_mrp::Envelope;
use ratv_mrp::proto::{
    PlaybackQueueRequestMessage, SetNowPlayingClientMessage, SetNowPlayingPlayerMessage,
    SetStateMessage, UpdateContentItemMessage,
};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::broadcast::error::RecvError;
use tokio::time::Instant;

const MEDIA_EVENTS: &[&str] = &[event::MEDIA_CONTROL, event::MEDIA_CONTROL_STATUS];

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let credentials = args.first().ok_or("missing credentials file")?;
    let host = args.get(1).ok_or("missing address")?;
    let addr = host::mdns_addr(host).ok_or("bad address")?;
    let tv = connect(credentials, addr).await?;
    let start = Instant::now();
    println!("=== connected");
    print_state(&tv, start);
    let result = run(&tv, start).await;
    let closed = tv.close().await;
    result?;
    closed?;
    Ok(())
}

async fn connect(
    credentials: &str,
    addr: SocketAddr,
) -> Result<AppleTv, Box<dyn std::error::Error>> {
    let credentials = credentials::load(credentials)?;
    let mut options = ScanOptions::default();
    if addr.is_ipv6() {
        options.bind = (std::net::Ipv6Addr::UNSPECIFIED, 0).into();
    }
    options.targets = vec![addr];
    let devices = scan(&options).await?;
    let device = devices.first().ok_or("device not found")?;
    let mut client = ClientOptions::default();
    client.play_pause_key_when_nothing_plays = std::env::var_os("PLAY_PAUSE_KEY").is_some();
    Ok(AppleTv::connect(&Endpoints::from(device), &credentials, &client).await?)
}

fn t(start: Instant) -> f64 {
    start.elapsed().as_secs_f64()
}

fn print_state(tv: &AppleTv, start: Instant) {
    let flags = tv.media_controls();
    let np = tv.now_playing().borrow().clone();
    println!(
        "[{:7.2}] STATE flags {flags:?}, now playing: app {:?}, state {:?}, title {:?}",
        t(start),
        np.app,
        np.state,
        np.title
    );
    println!("[{:7.2}] STATE known {}", t(start), tv.now_playing_known());
    if let Some(m) = tv.mrp() {
        let mnp = m.now_playing().borrow().clone();
        println!(
            "[{:7.2}] STATE mrp now playing: app {:?}, state {:?}, title {:?}, commands {}",
            t(start),
            mnp.app,
            mnp.state,
            mnp.title,
            mnp.commands.len()
        );
    }
    if let Some(c) = tv.companion() {
        let cnp = c.now_playing().borrow().clone();
        println!(
            "[{:7.2}] STATE companion now playing: app {:?}, state {:?}, title {:?}",
            t(start),
            cnp.app,
            cnp.state,
            cnp.title
        );
    }
}

async fn run(tv: &AppleTv, start: Instant) -> Result<(), Box<dyn std::error::Error>> {
    let companion = tv.companion().ok_or("Companion not connected")?;
    let mrp = tv.mrp().ok_or("MRP not connected")?;
    let mut events = companion.events();
    let mut messages = mrp.messages();
    let mut now_playing = tv.now_playing();
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    loop {
        tokio::select! {
            line = lines.next_line() => {
                let Some(line) = line? else { break };
                let line = line.trim();
                if line == "quit" {
                    break;
                }
                command(tv, line, start).await;
            }
            e = events.recv() => match e {
                Ok(e) => print_event(e, start),
                Err(RecvError::Lagged(n)) => println!("[{:7.2}] lagged {n}", t(start)),
                Err(RecvError::Closed) => break,
            },
            m = messages.recv() => match m {
                Ok(m) => print_message(&m, start),
                Err(RecvError::Lagged(n)) => println!("[{:7.2}] lagged {n}", t(start)),
                Err(RecvError::Closed) => break,
            },
            r = now_playing.changed() => {
                if r.is_err() {
                    break;
                }
                let np = now_playing.borrow_and_update().clone();
                println!(
                    "[{:7.2}] WATCH now playing: app {:?}, state {:?}, title {:?}",
                    t(start),
                    np.app,
                    np.state,
                    np.title
                );
            }
        }
    }
    Ok(())
}

async fn command(tv: &AppleTv, line: &str, start: Instant) {
    let (Some(companion), Some(mrp)) = (tv.companion(), tv.mrp()) else {
        println!("not connected");
        return;
    };
    let names: &[&str] = match line {
        "all" => &["interest", "cnp", "actions", "queue"],
        other => &[other][..],
    };
    for name in names.iter().copied() {
        println!("[{:7.2}] -> {name}", t(start));
        let result = match name {
            "state" => {
                print_state(tv, start);
                Ok(())
            }
            "interest" => {
                companion
                    .send_event(&Interest {
                        register: MEDIA_EVENTS,
                        deregister: &[],
                    })
                    .await
            }
            "reinterest" => {
                let removed = companion
                    .send_event(&Interest {
                        register: &[],
                        deregister: MEDIA_EVENTS,
                    })
                    .await;
                match removed {
                    Ok(()) => {
                        companion
                            .send_event(&Interest {
                                register: MEDIA_EVENTS,
                                deregister: &[],
                            })
                            .await
                    }
                    err => err,
                }
            }
            "cnp" => companion.request(&FetchNowPlaying).await.map(|_| ()),
            "actions" => companion.request(&FetchSupportedActions).await.map(|_| ()),
            "queue" => queue(mrp, start).await,
            "mrp_refresh" => mrp.refresh().await,
            "refresh" => tv.refresh().await,
            "play" => tv.play().await,
            "pause" => tv.pause().await,
            "pp" => tv.play_pause().await,
            "toggle" => mrp.command(Command::TogglePlayPause).await,
            "key" => tv.press(Key::PlayPause).await,
            "home" => tv.press(Key::Home).await,
            "off" => tv.turn_off().await,
            "wake" => tv.press(Key::Wake).await,
            "on" => {
                // In a task, so that events are printed while it waits.
                let tv = tv.clone();
                tokio::spawn(async move {
                    let result = tv.turn_on().await;
                    println!("[{:7.2}] <- turn_on returned: {result:?}", t(start));
                });
                Ok(())
            }
            "power" => {
                println!("[{:7.2}] POWER {:?}", t(start), tv.last_power_state());
                Ok(())
            }
            m if m.starts_with("launch ") => tv.launch_app(m[7..].trim()).await,
            m if m.starts_with("mark") => {
                println!("[{:7.2}] ===== MARK {}", t(start), m[4..].trim());
                Ok(())
            }
            other => {
                println!("unknown command {other:?}");
                Ok(())
            }
        };
        match result {
            Ok(()) => println!("[{:7.2}] <- {name} ok", t(start)),
            Err(err) => println!("[{:7.2}] <- {name} failed: {err}", t(start)),
        }
    }
}

async fn queue(mrp: &ratv::mrp::Client, start: Instant) -> Result<(), ratv::Error> {
    let request = PlaybackQueueRequestMessage {
        location: Some(0),
        length: Some(1),
        include_metadata: Some(true),
        ..Default::default()
    };
    let env = mrp.request(&request).await?;
    let msg: SetStateMessage = env.payload()?;
    println!("[{:7.2}] queue reply: {}", t(start), set_state(&msg));
    Ok(())
}

fn print_event(e: Event, start: Instant) {
    match e {
        Event::MediaControl(flags) => {
            println!("[{:7.2}] EVENT MediaControl {flags:?}", t(start));
        }
        other => println!("[{:7.2}] EVENT {other:?}", t(start)),
    }
}

fn set_state(msg: &SetStateMessage) -> String {
    let titles: Vec<_> = msg
        .playback_queue
        .iter()
        .flat_map(|q| &q.content_items)
        .map(|i| i.metadata.as_ref().and_then(|m| m.title.clone()))
        .collect();
    format!(
        "state {:?}, player {:?}, queue {}, titles {titles:?}",
        msg.playback_state,
        msg.player_path,
        msg.playback_queue.is_some()
    )
}

fn print_message(env: &Envelope, start: Instant) {
    let time = t(start);
    let text = if env.is::<SetStateMessage>() {
        env.payload::<SetStateMessage>()
            .map(|m| format!("SET_STATE {}", set_state(&m)))
    } else if env.is::<SetNowPlayingClientMessage>() {
        env.payload::<SetNowPlayingClientMessage>()
            .map(|m| format!("SET_NOW_PLAYING_CLIENT {:?}", m.client))
    } else if env.is::<SetNowPlayingPlayerMessage>() {
        env.payload::<SetNowPlayingPlayerMessage>()
            .map(|m| format!("SET_NOW_PLAYING_PLAYER {:?}", m.player_path))
    } else if env.is::<UpdateContentItemMessage>() {
        env.payload::<UpdateContentItemMessage>().map(|m| {
            let titles: Vec<_> = m
                .content_items
                .iter()
                .map(|i| i.metadata.as_ref().and_then(|m| m.title.clone()))
                .collect();
            format!("UPDATE_CONTENT_ITEM titles {titles:?}")
        })
    } else {
        Ok(format!("kind {}", env.kind()))
    };
    match text {
        Ok(text) => println!("[{time:7.2}] MRP {text}"),
        Err(err) => println!("[{time:7.2}] MRP kind {} unreadable: {err}", env.kind()),
    }
}
