use std::{env::args, error::Error, time::Duration};

use encoding_rs::UTF_16BE;
use futures::SinkExt;
use tokio_serial::SerialPortBuilderExt;
use tokio_stream::StreamExt;
use tokio_util::codec::Decoder;

use crate::{
    config::Config,
    data::{
        Encode as _,
        cmd::Packet,
        codec::{Message, MessageCodec},
        event::KeyMethod,
    },
    players::spotify,
    theme::pack,
};

mod config;
mod data;
mod players;
mod theme;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // // authenticate with spotify
    // let mut player = spotify::setup().await?;

    // // get active device
    // let device = spotify::active_device(&mut player).await?;
    // let device = device.as_ref().map(|s| s.as_str());
    // println!("active spotify device: {:?}", device);

    // get config path
    let config = args().skip(1).next().expect("need config path");

    // read config
    let config = tokio::fs::read_to_string(config).await?;

    // parse config
    let config: Config = serde_yaml::from_str(&config)?;

    // open port
    let port = tokio_serial::new(config.serial.port, config.serial.baud).open_native_async()?;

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

    let theme_bytes = pack::sample_pack().encode();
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

                // grab action from config
                let action = &config.actions[event.parameters.row][event.parameters.col];
                println!("exec: {}", action);

                // handle spotify events
                if action.starts_with("spotify:") {
                    // spotify::play(&mut player, device, &action).await?;
                }

                // handler play/pause
                if action == "play/pause" {
                    // spotify::toggle_pause(&mut player, device).await?;
                }
            }
            _ = refresher.tick() => {
                // refresh spotify token
                println!("refreshing spotify token...");
                // player.refresh_token().await?;
            }
        }
    }
}
