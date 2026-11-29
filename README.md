# vynlmusic-rs

A YouTube Music client in Rust.

## What's in here

- `search_songs` / `search_albums` / `search_playlists` with YouTube Music
  search filters (`EgWKAQIIAQ%3D%3D` and friends)
- `TrackKind::{Song, Video}` — authoritative song-vs-video discrimination,
  straight from YouTube Music
- `playback/player`, `playback/stream`, `AudioStream` — audio stream resolution
  and ranged playback with url renewal
- `playback/potoken` and `playback/deobf` — PO token generation and signature
  deobfuscation, using a bundled QuickJS runtime (`rquickjs`)
- `api/browse`, `api/library`, `api/mutate` — albums, playlists, artists, and
  authenticated library actions

## Layout

- `api/` — browse, search, library, radio, mutate endpoints
- `client/` — HTTP client, auth/cookies, request execution
- `parse/` — response parsing, navigation helpers, dedup
- `playback/` — player resolution, streams, PO tokens, deobf
- `models`, `error`, `util` — shared types and helpers

## Features

- `js` (default) — the embedded JavaScript runtime used to sign player
  requests. Browsing, searching and guest playback need no JavaScript engine.
  Build with `--no-default-features` for a smaller client that can still
  resolve and stream guest audio.

## Status

Unreleased, v0.1.0. Treat the API as unstable. Licensed GPL-3.0-or-later.
