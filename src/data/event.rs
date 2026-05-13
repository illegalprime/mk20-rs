use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct KeyEvent {
    pub(crate) method: KeyMethod,
    pub(crate) parameters: KeyParameters,
}

impl KeyEvent {
    pub(crate) const JSON_MAGIC: [u8; 4] = [0xa1, 0xa5, 0x5a, 0x5e];
    pub(crate) const SIZE_OFFSET: usize = 8;
    pub(crate) const DATA_OFFSET: usize = 8;
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum KeyMethod {
    KeyStateChanged,
}

#[derive(Debug, Deserialize)]
pub(crate) struct KeyParameters {
    pub(crate) col: usize,
    pub(crate) row: usize,
    pub(crate) pressed: bool,
}
