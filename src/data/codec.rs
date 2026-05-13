use tokio_util::codec::{Decoder, Encoder};

use crate::data::{
    Encode,
    cmd::{Command, Packet, PacketType},
    event::KeyEvent,
};

#[derive(Debug)]
pub(crate) enum Message {
    Event(KeyEvent),
    Reply(Packet),
}

pub(crate) struct MessageCodec;

impl MessageCodec {
    fn decode_event(
        &mut self,
        src: &mut tokio_util::bytes::BytesMut,
        idx: usize,
    ) -> Result<Option<Message>, std::io::Error> {
        // check if we can read the length
        let size_offset = idx + KeyEvent::JSON_MAGIC.len() + KeyEvent::SIZE_OFFSET;
        let Some(size) = src.get(size_offset).copied() else {
            return Ok(None);
        };

        // check if we have enough for the whole packet
        let start = size_offset + KeyEvent::DATA_OFFSET;
        let end = start + size as usize;
        if end >= src.len() {
            return Ok(None);
        }

        // we have a packet, take it off the buffer
        let data = src.split_to(end);

        // attempt to parse the data
        let Ok(json) = serde_json::from_slice::<KeyEvent>(&data[start..]) else {
            // TODO: figure out what to do with errors
            eprintln!("failed to parse event: {:?}", &data[start..]);
            return Ok(None);
        };

        Ok(Some(Message::Event(json)))
    }

    fn decode_reply(
        &mut self,
        src: &mut tokio_util::bytes::BytesMut,
        idx: usize,
    ) -> Result<Option<Message>, std::io::Error> {
        // check if we have an entire header
        let i_header = idx + Packet::PACKET_MAGIC.len();
        let body = i_header + Packet::HEADER_LEN;
        if body >= src.len() {
            return Ok(None);
        }

        // parse the header
        let header = &src[i_header..body];
        let packet_type = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
        let command = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
        let size = u32::from_le_bytes([header[8], header[9], header[10], header[11]]);
        let _crc = u32::from_le_bytes([header[12], header[13], header[14], header[15]]);

        eprintln!("parsed header: {:?}", header);

        let Some(packet_type) = PacketType::from_repr(packet_type) else {
            eprintln!("failed to parse packet type: {}", packet_type);
            return Ok(None);
        };
        let Some(command) = Command::from_repr(command) else {
            eprintln!("failed to parse command: {}", command);
            return Ok(None);
        };

        // check if we have the whole packet
        let end = body + size as usize;
        if end >= src.len() {
            return Ok(None);
        }

        // grab the payload
        let data = src.split_to(end);

        Ok(Some(Message::Reply(Packet {
            packet_type,
            command,
            payload: data.to_vec(),
        })))
    }
}

impl Decoder for MessageCodec {
    type Item = Message;

    type Error = std::io::Error;

    fn decode(
        &mut self,
        src: &mut tokio_util::bytes::BytesMut,
    ) -> Result<Option<Self::Item>, Self::Error> {
        // check which type of packet we have
        let is_json = src
            .windows(KeyEvent::JSON_MAGIC.len())
            .position(|w| w == KeyEvent::JSON_MAGIC);
        let is_reply = src
            .windows(Packet::PACKET_MAGIC.len())
            .position(|w| w == Packet::PACKET_MAGIC);

        eprintln!("parsing... {:?}", (is_json, is_reply));

        match (is_json, is_reply) {
            (None, None) => Ok(None),
            (None, Some(i)) => self.decode_reply(src, i),
            (Some(i), None) => self.decode_event(src, i),
            (Some(a), Some(b)) if a < b => self.decode_event(src, a),
            (Some(_), Some(i)) => self.decode_reply(src, i),
        }
    }
}

impl Encoder<Packet> for MessageCodec {
    type Error = std::io::Error;

    fn encode(
        &mut self,
        item: Packet,
        dst: &mut tokio_util::bytes::BytesMut,
    ) -> Result<(), Self::Error> {
        dst.extend(item.encode());
        Ok(())
    }
}
