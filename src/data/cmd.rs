//! Keyboard Command Protocol

use strum::FromRepr;

use crate::data::{
    Encode,
    qt::{QMapString, qstr},
};

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, FromRepr)]
pub(crate) enum PacketType {
    Cmd = 0,
    File = 1,
    CmdAck = 2,
    FileAck = 3,
    Raw = 4, // internal use
}

#[repr(u32)]
#[derive(Debug, Clone, Copy, FromRepr)]
pub(crate) enum Command {
    FindDevice = 0,
    SendSystemDataToDevice = 1,
    SetDeviceReload = 2,
    GetDeviceTheme = 3,
    SetDeviceBl = 4,
    SetDeviceScanState = 5,
    FileStart = 6,
    FileEnd = 7,
    GetDeviceVersion = 8,
    SetDeviceCanvasflip = 9,
    GetDeviceScreenmessage = 10,
    SetDeviceDeleteTheme = 11,
    SendPixmap = 12,
    DeviceProactiveEscalation = 13,
    RequestUploadKey = 14,
    SendJson = 15,
}

#[derive(Debug)]
pub(crate) struct Packet {
    pub(crate) packet_type: PacketType,
    pub(crate) command: Command,
    pub(crate) payload: Vec<u8>,
}

impl Default for Packet {
    fn default() -> Self {
        Self {
            packet_type: PacketType::Cmd,
            command: Command::FindDevice,
            payload: QMapString::new().encode(),
        }
    }
}

impl Packet {
    pub(crate) const PACKET_MAGIC: &[u8; 22] = b"AA551234 FIXEDCMDHEAD ";
    pub(crate) const HEADER_LEN: usize = 16; // 16 bytes of header info

    pub(crate) fn find_device() -> Self {
        Packet {
            command: Command::FindDevice,
            ..Default::default()
        }
    }

    pub(crate) fn version_info() -> Self {
        Packet {
            command: Command::GetDeviceVersion,
            ..Default::default()
        }
    }

    pub(crate) fn bytes(payload: Vec<u8>) -> Self {
        Packet {
            payload,
            packet_type: PacketType::Raw,
            command: Command::FindDevice,
        }
    }

    pub(crate) fn upload(path: String, file: &Vec<u8>) -> (Self, Self) {
        let size = file.len() as u32;
        let crc = crc32fast::hash(&file);

        (
            Packet {
                packet_type: PacketType::Cmd,
                command: Command::FileStart,
                payload: QMapString::from([(qstr(&path), qstr(size.to_string()))]).encode(),
            },
            Packet {
                packet_type: PacketType::Cmd,
                command: Command::FileEnd,
                payload: QMapString::from([(qstr(&path), qstr(crc.to_string()))]).encode(),
            },
        )
    }

    pub(crate) fn reload_device(path: String) -> Self {
        Packet {
            command: Command::SetDeviceReload,
            payload: path.into_bytes(),
            ..Default::default()
        }
    }
}

impl Encode for Packet {
    fn encode(&self) -> Vec<u8> {
        if self.packet_type == PacketType::Raw {
            return self.payload.clone();
        }
        [
            Self::PACKET_MAGIC.as_slice(),
            (self.packet_type as u32).to_le_bytes().as_slice(),
            (self.command as u32).to_le_bytes().as_slice(),
            (self.payload.len() as u32).to_le_bytes().as_slice(),
            (crc32fast::hash(&self.payload) & u32::MAX)
                .to_le_bytes()
                .as_slice(),
            &self.payload,
        ]
        .concat()
    }
}

#[cfg(test)]
mod test {
    use crate::data::{Encode, cmd::Packet};

    #[test]
    fn test_find_device_packet() {
        let bytes = Packet::find_device().encode();
        let correct = [
            0x41, 0x41, 0x35, 0x35, 0x31, 0x32, 0x33, 0x34, 0x20, 0x46, 0x49, 0x58, 0x45, 0x44,
            0x43, 0x4d, 0x44, 0x48, 0x45, 0x41, 0x44, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x1c, 0xdf, 0x44, 0x21, 0x00, 0x00, 0x00, 0x00,
        ];
        assert_eq!(bytes, correct)
    }
}
