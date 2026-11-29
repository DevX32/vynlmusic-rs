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

pub mod api;
pub mod client;
pub mod error;
pub mod models;
pub mod parse;
pub mod playback;
pub(crate) mod util;

pub use client::context::Client;
pub use client::{NetworkBlocked, YtMusic};
pub use error::Error;
pub use models::*;
pub use playback::player::SignInRequired;
pub use playback::potoken::Minter;
pub use playback::stream::{AudioStream, Locator};
