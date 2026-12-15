use anyhow::{Context as _, Result};
use serde_json::{Value, json};

use crate::client::YtMusic;
use crate::client::context::{Client, random_string};
use crate::models::Track;
use crate::parse;
use crate::parse::nav::Nav as _;

const PING_HOST: &str = "music.youtube.com";

impl YtMusic {
    pub async fn record_play(&self, video_id: &str) -> Result<()> {
        if !self.is_authenticated() {
            return Ok(());
        }
        let cpn = random_string(16);
        let payload = json!({
            "videoId": video_id,
            "cpn": cpn,
            "contentCheckOk": true,
            "racyCheckOk": true,
        });
        let response = self.execute("player", Client::Music, payload).await?;
        let url = playback_ping(&response, &cpn)
            .with_context(|| format!("the player names no playback ping for {video_id}"))?;
        self.ping(&url).await?;
        log::debug!("history: recorded a play of {video_id}");
        Ok(())
    }

    pub async fn history(&self) -> Result<Vec<Track>> {
        let response = self
            .execute("browse", Client::Music, json!({ "browseId": "FEmusic_history" }))
            .await?;
        let mut tracks = Vec::new();
        for shelf in parse::find_renderers(&response, "musicShelfRenderer")
            .into_iter()
            .chain(parse::find_renderers(
                &response,
                "musicPlaylistShelfRenderer",
            ))
        {
            for item in shelf.items(&["contents"]) {
                if let Some(track) = parse::list_item_track(item) {
                    tracks.push(track);
                }
            }
        }
        Ok(tracks)
    }
}

fn playback_ping(response: &Value, cpn: &str) -> Option<String> {
    let base = response
        .pointer("/playbackTracking/videostatsPlaybackUrl/baseUrl")
        .and_then(Value::as_str)?;
    let mut url = reqwest::Url::parse(base).ok()?;
    url.set_host(Some(PING_HOST)).ok()?;
    url.query_pairs_mut()
        .append_pair("ver", "2")
        .append_pair("c", Client::Music.name())
        .append_pair("cpn", cpn);
    Some(url.into())
}
