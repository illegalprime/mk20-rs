use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Config {
    pub(crate) serial: SerialConfig,
    pub(crate) actions: [[String; 5]; 4],
}

#[derive(Deserialize)]
pub(crate) struct SerialConfig {
    pub(crate) port: String,
    pub(crate) baud: u32,
}
