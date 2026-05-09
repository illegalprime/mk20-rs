use rspotify::{
    AuthCodeSpotify, Config, Credentials, OAuth,
    model::{AlbumId, PlaylistId, TrackId},
    prelude::*,
    scopes,
};

pub(crate) async fn setup() -> Result<AuthCodeSpotify, Box<dyn std::error::Error>> {
    // configure spotify client
    let spotify = AuthCodeSpotify::with_config(
        Credentials::from_env().expect("need spotify creds"),
        OAuth::from_env(scopes!(
            "user-read-private",
            "user-read-currently-playing",
            "user-read-playback-state",
            "user-modify-playback-state"
        ))
        .expect("invalid scopes"),
        Config {
            token_refreshing: true,
            ..Default::default()
        },
    );

    // this will open a browser for the user to authorize
    let url = spotify.get_authorize_url(false)?;
    spotify.prompt_for_token(&url).await?;

    // api check
    let user = spotify.current_user().await.unwrap();
    println!("Hello, {}!", user.display_name.unwrap());

    // return client
    Ok(spotify)
}

pub(crate) async fn active_device(
    player: &mut AuthCodeSpotify,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let state = player.current_playback(None, None::<Vec<_>>).await?;
    Ok(state.and_then(|s| s.device.id))
}

pub(crate) async fn play(
    player: &mut AuthCodeSpotify,
    device_id: Option<&str>,
    track: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if track.contains(":playlist:") {
        player
            .start_context_playback(
                PlayContextId::Playlist(PlaylistId::from_uri(track).unwrap()),
                device_id,
                Some(rspotify::model::Offset::Position(chrono::Duration::zero())),
                None,
            )
            .await?;
    } else if track.contains(":album:") {
        player
            .start_context_playback(
                PlayContextId::Album(AlbumId::from_uri(track).unwrap()),
                device_id,
                None,
                None,
            )
            .await?;
    } else if track.contains(":track:") {
        player
            .start_uris_playback(
                [PlayableId::Track(TrackId::from_uri(track).unwrap())],
                device_id,
                None,
                None,
            )
            .await?;
    } else {
        println!("unrecognized spotify uri: {}", track);
    }
    Ok(())
}

pub(crate) async fn toggle_pause(
    player: &mut AuthCodeSpotify,
    device_id: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    // get current playback
    let state = player.current_playback(None, None::<Vec<_>>).await?;

    // toggle
    if state.map(|s| s.is_playing).unwrap_or(false) {
        player.pause_playback(device_id).await?;
    } else {
        player.resume_playback(device_id, None).await?;
    }

    Ok(())
}
