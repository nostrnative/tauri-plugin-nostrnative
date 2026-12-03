//! `fetch_calendar_events_core` against a local relay plus a relay that never
//! completes its websocket handshake.

use std::net::TcpListener;
use std::time::{Duration, Instant};

use nostr_relay_builder::prelude::*;
use nostr_sdk::Client;
use tauri_plugin_nostrnative::calendar;
use tauri_plugin_nostrnative::utils::RELAY_CONNECT_TIMEOUT;

fn calendar_event(keys: &Keys, kind: u16, identifier: &str, tags: Vec<Tag>) -> Event {
    EventBuilder::new(Kind::from(kind), "")
        .tag(Tag::identifier(identifier))
        .tags(tags)
        .sign_with_keys(keys)
        .expect("sign event")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn fetch_returns_every_filter_without_waiting_for_a_dead_relay() {
    let relay = LocalRelay::new(RelayBuilder::default());
    relay.run().await.expect("relay starts");
    let live_url = relay.url().await.to_string();

    // Accepts TCP connections into the backlog but never answers the
    // websocket handshake, like a relay behind a black hole.
    let dead = TcpListener::bind("127.0.0.1:0").expect("bind dead relay");
    let dead_url = format!("ws://{}", dead.local_addr().expect("dead addr"));

    let user = Keys::generate();
    let other = Keys::generate();
    let own_event = calendar_event(&user, 31923, "own", vec![]);
    let invite = calendar_event(
        &other,
        31922,
        "invite",
        vec![Tag::public_key(user.public_key())],
    );

    let publisher = Client::new(other.clone());
    publisher.add_relay(&live_url).await.expect("add relay");
    publisher.connect().await;
    publisher.send_event(&own_event).await.expect("publish own");
    publisher.send_event(&invite).await.expect("publish invite");

    let started = Instant::now();
    let events = calendar::fetch_calendar_events_core(
        &user.public_key().to_hex(),
        None,
        &[live_url, dead_url],
        None,
        None,
        None,
        None,
        None,
    )
    .await
    .expect("fetch");
    let elapsed = started.elapsed();

    let mut ids: Vec<String> = events.into_iter().map(|e| e.id).collect();
    ids.sort();
    let mut expected = vec![own_event.id.to_hex(), invite.id.to_hex()];
    expected.sort();
    assert_eq!(ids, expected, "authored and p-tagged events, once each");
    // The 10 s REQ timeout must not be paid for the dead relay.
    assert!(
        elapsed < RELAY_CONNECT_TIMEOUT + Duration::from_secs(3),
        "fetch took {elapsed:?}"
    );
}
