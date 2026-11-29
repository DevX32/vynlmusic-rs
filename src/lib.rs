//! YouTube Music client for Rust.
//!
//! ```no_run
//! # async fn demo() -> anyhow::Result<()> {
//! let yt = vynlmusic::YtMusic::anonymous();
//! let songs = yt.search_songs("daft punk").await?;
//! for song in songs.iter().take(5) {
//!     println!("{}", song.title);
//! }
//! # Ok(())
//! # }
//! ```

#[path = "api/browse.rs"]
pub mod browse;
pub mod client;
pub(crate) use client::context;
#[path = "parse/dedup.rs"]
pub mod dedup;
#[cfg(feature = "js")]
#[path = "playback/deobf.rs"]
pub mod deobf;
pub mod error;
#[path = "api/library.rs"]
pub mod library;
pub mod models;
#[path = "api/mutate.rs"]
pub mod mutate;
#[path = "parse/nav.rs"]
pub mod nav;
pub mod parse;
#[path = "playback/player.rs"]
pub mod player;
#[path = "playback/potoken.rs"]
pub mod potoken;
#[path = "api/radio.rs"]
pub mod radio;
#[path = "api/search.rs"]
pub mod search;
#[path = "playback/stream.rs"]
pub mod stream;
pub(crate) mod util;

pub use client::{NetworkBlocked, YtMusic};
pub use context::Client;
pub use error::Error;
pub use models::*;
pub use player::SignInRequired;
pub use potoken::Minter;
pub use stream::{AudioStream, Locator};
