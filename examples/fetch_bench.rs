//! fetch_bench: time `calendar::fetch_calendar_events_core` against live relays.
//!
//! Each run calls the real fetch function with a fresh client (as the app
//! does on every command) and the default calendar filters, then prints the
//! wall-clock time and the number of events returned.
//!
//! Usage (from the nostrnative repo):
//!
//! ```text
//! cargo run --release --example fetch_bench -- [--runs N] [--pubkey HEX] [RELAY ...]
//! ```
//!
//! Without relays it uses the default set below. Runs are spaced by 2 s so
//! relays that rate-limit connection bursts are not provoked.

use std::time::{Duration, Instant};

use tauri_plugin_nostrnative::calendar::fetch_calendar_events_core;

const DEFAULT_PUBKEY: &str = "3d8333c5a3467c62b055c72f7f197df161faad20a5219ae694a92457c0e48a7c";
const DEFAULT_RELAYS: &[&str] = &[
    "wss://relay.damus.io",
    "wss://nos.lol",
    "wss://relay.primal.net",
    "wss://relay.0xchat.com",
    "wss://nostr.oxtr.dev",
    "wss://relay.nostriot.com",
    "wss://theforest.nostr1.com",
];

#[tokio::main]
async fn main() {
    let mut runs: usize = 5;
    let mut pubkey = DEFAULT_PUBKEY.to_string();
    let mut relays: Vec<String> = Vec::new();

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--runs" => {
                runs = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .expect("--runs needs a number");
            }
            "--pubkey" => pubkey = args.next().expect("--pubkey needs a value"),
            _ => relays.push(arg),
        }
    }
    assert!(runs > 0, "--runs must be at least 1");
    if relays.is_empty() {
        relays = DEFAULT_RELAYS.iter().map(|r| r.to_string()).collect();
    }

    let mut times_ms = Vec::with_capacity(runs);
    for run in 0..runs {
        if run > 0 {
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
        let started = Instant::now();
        let result =
            fetch_calendar_events_core(&pubkey, None, &relays, None, None, None, None, None).await;
        let elapsed_ms = started.elapsed().as_millis();
        match result {
            Ok(events) => println!("run {run}: {elapsed_ms} ms, {} events", events.len()),
            Err(e) => println!("run {run}: {elapsed_ms} ms, error: {e}"),
        }
        times_ms.push(elapsed_ms);
    }

    times_ms.sort_unstable();
    println!("median: {} ms over {runs} runs", times_ms[runs / 2]);
}
