# vynlmusic-rs

A YouTube Music client in Rust.

## What's in here

- `search_songs` / `search_albums` / `search_playlists` with YouTube Music
  search filters (`EgWKAQIIAQ%3D%3D` and friends)
- `TrackKind::{Song, Video}` — authoritative song-vs-video discrimination,
  straight from YouTube Music
- `player.rs` / `stream.rs` / `AudioStream` — audio stream resolution and
  ranged playback with url renewal
- `potoken.rs` and `deobf.rs` — PO token generation and signature
  deobfuscation, using a bundled QuickJS runtime (`rquickjs`)
- `browse.rs` / `library.rs` / `mutate.rs` — albums, playlists, artists,
  and authenticated library actions

## Features

- `js` (default) — the embedded JavaScript runtime used to sign player
  requests. Browsing, searching and guest playback need no JavaScript engine.
  Build with `--no-default-features` for a smaller client that can still
  resolve and stream guest audio.

## Status

Unreleased, v0.1.0. Treat the API as unstable. Licensed GPL-3.0-or-later.
