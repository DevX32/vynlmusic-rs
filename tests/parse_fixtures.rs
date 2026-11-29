use std::fs;

#[test]
fn list_item_song_fixture() {
    let body = fs::read_to_string("tests/fixtures/list_item_song.json").expect("fixture");
    let item: serde_json::Value = serde_json::from_str(&body).expect("json");
    let track = vynlmusic::parse::list_item_track(&item).expect("track");
    assert_eq!(track.video_id.as_deref(), Some("abc123"));
    assert_eq!(track.title, "Song Title");
    assert_eq!(track.artists[0].id.as_deref(), Some("UCxyz"));
    assert_eq!(
        track.album.as_ref().and_then(|a| a.id.as_deref()),
        Some("MPREb_1")
    );
    assert_eq!(track.duration, Some(std::time::Duration::from_secs(201)));
    assert!(track.explicit);
}

#[test]
fn panel_track_fixture() {
    let body = fs::read_to_string("tests/fixtures/panel_track.json").expect("fixture");
    let item: serde_json::Value = serde_json::from_str(&body).expect("json");
    let track = vynlmusic::parse::panel_track(&item).expect("track");
    assert_eq!(track.video_id.as_deref(), Some("vid1"));
    assert_eq!(track.title, "Radio Song");
    assert_eq!(track.artists[0].name, "Someone");
    assert_eq!(
        track.album.as_ref().map(|a| a.name.as_str()),
        Some("An Album")
    );
    assert_eq!(track.set_video_id.as_deref(), Some("set9"));
}

#[test]
fn two_row_album_fixture() {
    let body = fs::read_to_string("tests/fixtures/two_row_album.json").expect("fixture");
    let item: serde_json::Value = serde_json::from_str(&body).expect("json");
    let album = vynlmusic::parse::two_row_album(&item).expect("album");
    assert_eq!(album.browse_id, "MPREb_9");
    assert_eq!(album.title, "Great Album");
    assert_eq!(album.year, Some(2019));
    assert_eq!(album.artists[0].name, "Artist");
}
