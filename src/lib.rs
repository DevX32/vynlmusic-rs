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

pub mod browse;
pub mod client;
pub(crate) mod context;
pub mod dedup;
#[cfg(feature = "js")]
pub mod deobf;
pub mod error;
pub mod library;
pub mod models;
pub mod mutate;
pub mod nav;
pub mod parse;
pub mod player;
pub mod potoken;
pub mod radio;
pub mod search;
pub mod stream;
pub(crate) mod util;

pub use client::{NetworkBlocked, YtMusic};
pub use context::Client;
pub use error::Error;
pub use models::*;
pub use player::SignInRequired;
pub use potoken::Minter;
pub use stream::{AudioStream, Locator};
