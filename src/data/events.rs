use serde::Deserialize;
use tokio_util::codec::Decoder;

#[derive(Debug, Deserialize)]
#[allow(unused)]
pub(crate) struct KeyEvent {
    pub(crate) method: KeyMethod,
    pub(crate) parameters: KeyParameters,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum KeyMethod {
    KeyStateChanged,
}

#[derive(Debug, Deserialize)]
#[allow(unused)]
pub(crate) struct KeyParameters {
    pub(crate) col: usize,
    pub(crate) row: usize,
    pub(crate) pressed: bool,
}

pub(crate) struct EventCodec;

impl EventCodec {
    const MAGIC: [u8; 4] = [0xa1, 0xa5, 0x5a, 0x5e];
    const SIZE_OFFSET: usize = 8;
    const DATA_OFFSET: usize = 8;
}

impl Decoder for EventCodec {
    type Item = KeyEvent;

    type Error = std::io::Error;

    fn decode(
        &mut self,
        src: &mut tokio_util::bytes::BytesMut,
    ) -> Result<Option<Self::Item>, Self::Error> {
        // check if magic header exists
        let Some(idx) = src
            .windows(Self::MAGIC.len())
            .position(|m| m == Self::MAGIC)
        else {
            return Ok(None);
        };

        // check if we can read the length
        let size_offset = idx + Self::MAGIC.len() + Self::SIZE_OFFSET;
        let Some(size) = src.get(size_offset).copied() else {
            return Ok(None);
        };

        // check if we have enough for the whole packet
        let start = size_offset + Self::DATA_OFFSET;
        let end = start + size as usize;
        if end >= src.len() {
            return Ok(None);
        }

        // we have a packet, take it off the buffer
        let data = src.split_to(end);

        // attempt to parse the data
        let Ok(json) = serde_json::from_slice(&data[start..]) else {
            // TODO: figure out what to do with errors
            eprintln!("failed to parse event: {:?}", &data[start..]);
            return Ok(None);
        };

        Ok(Some(json))
    }
}
