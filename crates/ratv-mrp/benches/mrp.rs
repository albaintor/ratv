//! MRP `SET_STATE` encode, decode and now-playing update, and a command as the client sends it.

#![allow(clippy::unwrap_used, reason = "benchmarks may unwrap")]

use std::hint::black_box;

use bytes::BytesMut;
use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use ratv_mrp::proto::{
    Command, CommandInfo, ContentItem, ContentItemMetadata, NowPlayingClient, NowPlayingInfo,
    PlaybackQueue, PlayerPath, SetNowPlayingClientMessage, SetStateMessage, SupportedCommands,
};
use ratv_mrp::{
    Header, NowPlayingState, PlaybackState, PlayerPathBytes, encode, frames, messages,
    try_encode_with_path,
};

/// A header with both fields, as each request has.
const BOTH: Header<'static> = Header {
    identifier: Some("1A1A1A1A-1A1A-1A1A-1A1A-1A1A1A1A1A1A"),
    unique_identifier: Some("2B2B2B2B-2B2B-2B2B-2B2B-2B2B2B2B2B2B"),
};

fn path() -> PlayerPath {
    PlayerPath {
        client: Some(NowPlayingClient {
            bundle_identifier: Some("com.apple.TVMusic".into()),
            display_name: Some("Music".into()),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// `SET_STATE` as sent when a song starts.
fn set_state() -> SetStateMessage {
    SetStateMessage {
        player_path: Some(path()),
        playback_state: Some(PlaybackState::Playing as i32),
        playback_state_timestamp: Some(100.0),
        now_playing_info: Some(NowPlayingInfo {
            artist: Some("Artist".into()),
            elapsed_time: Some(10.0),
            timestamp: Some(1000.0),
            playback_rate: Some(1.0),
            ..Default::default()
        }),
        supported_commands: Some(SupportedCommands {
            supported_commands: (0..30)
                .map(|i| CommandInfo {
                    command: Some(i),
                    enabled: Some(true),
                    ..Default::default()
                })
                .collect(),
        }),
        playback_queue: Some(PlaybackQueue {
            location: Some(0),
            content_items: vec![ContentItem {
                identifier: Some("item".into()),
                metadata: Some(ContentItemMetadata {
                    title: Some("Song".into()),
                    album_name: Some("Album".into()),
                    duration: Some(240.0),
                    ..Default::default()
                }),
                ..Default::default()
            }],
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn mrp(c: &mut Criterion) {
    let msg = set_state();
    let mut out = BytesMut::new();
    encode(&msg, Header::default(), &mut out);
    let bytes = out.clone().freeze();

    let mut g = c.benchmark_group("mrp");
    g.throughput(Throughput::Bytes(bytes.len() as u64));
    g.bench_function("encode_set_state", |b| {
        b.iter(|| {
            out.clear();
            encode(black_box(&msg), Header::default(), &mut out);
        });
    });
    g.bench_function("decode_set_state", |b| {
        b.iter(|| {
            let env = frames(black_box(bytes.clone())).next().unwrap().unwrap();
            env.payload::<SetStateMessage>().unwrap()
        });
    });

    let mut client = BytesMut::new();
    encode(
        &SetNowPlayingClientMessage {
            client: path().client,
        },
        Header::default(),
        &mut client,
    );
    let client = frames(client.freeze()).next().unwrap().unwrap();
    g.bench_function("apply_set_state", |b| {
        b.iter_batched(
            || {
                let mut s = NowPlayingState::new();
                s.apply(&client).unwrap();
                s
            },
            |mut s| {
                let env = frames(bytes.clone()).next().unwrap().unwrap();
                s.apply(&env).unwrap();
                s.now_playing()
            },
            criterion::BatchSize::SmallInput,
        );
    });
    g.finish();

    // A command with both header fields and the player path, and the read of its identifier.
    let mut state = NowPlayingState::new();
    state.apply(&client).unwrap();
    let path = PlayerPathBytes::new("TV", 1, state.active_player().unwrap()).unwrap();
    let mut play = messages::command(Command::Play);
    messages::resolve_command(&mut play, "3C3C3C3C-3C3C-3C3C-3C3C-3C3C3C3C3C3C");
    out.clear();
    try_encode_with_path(&play, BOTH, Some(&path), usize::MAX, &mut out).unwrap();
    let command = frames(out.clone().freeze()).next().unwrap().unwrap();

    let mut g = c.benchmark_group("mrp_command");
    g.throughput(Throughput::Bytes(out.len() as u64));
    g.bench_function("encode_command_with_path", |b| {
        b.iter(|| {
            out.clear();
            try_encode_with_path(
                black_box(&play),
                BOTH,
                Some(black_box(&path)),
                usize::MAX,
                &mut out,
            )
        });
    });
    g.bench_function("identifier_uuid", |b| {
        b.iter(|| black_box(&command).identifier_uuid());
    });
    g.finish();
}

criterion_group!(benches, mrp);
criterion_main!(benches);
