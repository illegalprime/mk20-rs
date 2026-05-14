use std::{env::args, error::Error, time::Duration};

use encoding_rs::UTF_16BE;
use futures::SinkExt;
use rspotify::clients::BaseClient as _;
use tokio_serial::SerialPortBuilderExt;
use tokio_stream::StreamExt;
use tokio_util::codec::Decoder;

use crate::{
    config::{ActionConfig, Config, TileConfig, TileExec},
    data::{
        Encode as _,
        cmd::Packet,
        codec::{Message, MessageCodec},
        event::KeyMethod,
    },
    players::spotify,
    theme::config::{GRID_COLS, GRID_ROWS},
};

mod config;
mod data;
mod players;
mod theme;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // get config path
    let config = args().skip(1).next().expect("need config path");

    // read config
    let config = tokio::fs::read_to_string(config).await?;

    // parse config
    let config: Config = serde_yaml::from_str(&config)?;

    let mut spotify_player = None;
    let mut spotify_device = None;
    if config.use_spotify.unwrap_or(true) {
        // authenticate with spotify
        let mut player = spotify::setup().await?;

        // get active device
        spotify_device = spotify::active_device(&mut player).await?;
        spotify_player = Some(player);
        println!("active spotify device: {:?}", spotify_device);
    }

    // open port
    let serial_cfg = config.serial.clone();
    let port = tokio_serial::new(serial_cfg.port, serial_cfg.baud).open_native_async()?;

    // build theme
    let theme_bytes = config.clone().pack()?.encode();

    // turn into codec
    let mut comms = MessageCodec.framed(port);

    comms.send(Packet::find_device()).await?;
    let _r = comms.try_next().await?;

    comms.send(Packet::version_info()).await?;
    let Some(Message::Reply(r)) = comms.try_next().await? else {
        panic!()
    };
    let (text, _, _) = UTF_16BE.decode(&r.payload[8..]); // str len
    println!("MK20: {:?}", text);

    let path = "/data/theme/MK20/Alphabet/Alphabet.Theme".to_string();

    println!("theme size: {} bytes", theme_bytes.len());
    let (start, end) = Packet::upload(path.clone(), &theme_bytes);

    comms.send(start).await?;
    let r = comms.try_next().await?;
    println!("reply: {:?}", r);

    for block in theme_bytes.chunks(4096) {
        comms.send(Packet::bytes(block.to_vec())).await?;
    }

    comms.send(end).await?;
    let r = comms.try_next().await?;
    println!("reply: {:?}", r);

    comms.send(Packet::reload_device(path.clone())).await?;
    let r = comms.try_next().await?;
    println!("reply: {:?}", r);

    // auth token refresh
    let mut refresher = tokio::time::interval(Duration::from_mins(10));

    // walk through each frame
    loop {
        tokio::select! {
            Some(msg) = comms.next() => {
                // drop failed parses
                let Ok(message) = msg else {
                    eprintln!("failed to parse: {:?}", msg);
                    continue;
                };

                println!("parsed: {:?}", message);

                // only json for now
                let Message::Event(event) = message else {
                    continue;
                };

                // only trigger on presses
                if event.method != KeyMethod::KeyStateChanged {
                    continue;
                }
                if !event.parameters.pressed {
                    continue;
                }

                // within bounds
                if event.parameters.row >= GRID_ROWS || event.parameters.col >= GRID_COLS {
                    continue;
                }

                // grab action from config
                let tile = &config.page_one.tiles[event.parameters.row as usize][event.parameters.col as usize];
                println!("exec: {:?}", tile);

                // only spotify events now
                let Some(TileConfig { exec: TileExec::Action(ActionConfig::Spotify(action)), .. }) = tile else {
                    continue;
                };
                let Some(ref mut player) = spotify_player else {
                    continue;
                };
                let device = spotify_device.as_ref().map(|s| s.as_str());

                // handle spotify events
                if action.starts_with("spotify:") {
                    spotify::play(player, device, &action).await?;
                }

                // handler play/pause
                if action == "play/pause" {
                    spotify::toggle_pause(player, device).await?;
                }
            }
            _ = refresher.tick() => {
                // refresh spotify token
                if let Some(ref mut player) = spotify_player {
                    println!("refreshing spotify token...");
                    player.refresh_token().await?;
                }
            }
        }
    }
}
