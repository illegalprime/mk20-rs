use base64::prelude::{BASE64_STANDARD, Engine};
use serde::{Serialize, Serializer};
use serde_json_fmt::JsonFormat;

use crate::data::{
    Encode as _,
    qt::{QMapVariant, QVariant},
};

pub(crate) const GRID_COLS: u32 = 5;
pub(crate) const GRID_ROWS: u32 = 4;

#[derive(Serialize)]
pub(crate) struct ThemeConfig {
    pub(crate) main: MainConfig,
    pub(crate) pages: Vec<PageConfig>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MainConfig {
    #[serde(with = "uuid::serde::hyphenated")]
    pub(crate) current_page: uuid::Uuid,
    pub(crate) version: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PageConfig {
    #[serde(with = "uuid::serde::hyphenated")]
    pub(crate) page_name: uuid::Uuid,
    pub(crate) canvas: CanvasConfig,
    pub(crate) encoder: Vec<EncoderConfig>,
    pub(crate) items: Vec<ItemConfig>,
}

#[derive(Serialize)]
pub(crate) struct CanvasConfig {
    pub(crate) canvas_w: usize,
    pub(crate) canvas_h: usize,
    pub(crate) canvas_rotate: bool,
    pub(crate) canvas_flip: bool,
    #[serde(rename = "showUnit")]
    pub(crate) show_unit: bool,
}

impl Default for CanvasConfig {
    fn default() -> Self {
        Self {
            canvas_w: 640,
            canvas_h: 656,
            canvas_rotate: false,
            canvas_flip: false,
            show_unit: true,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EncoderConfig {
    pub(crate) col: usize,
    pub(crate) row: usize,
    pub(crate) keycode: u64,
    pub(crate) key_string: &'static str,
}

impl EncoderConfig {
    pub(crate) fn knobs() -> Vec<Self> {
        vec![
            EncoderConfig {
                col: 0,
                row: 103,
                keycode: 0,
                key_string: "",
            },
            EncoderConfig {
                col: 0,
                row: 104,
                keycode: 0,
                key_string: "",
            },
        ]
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ItemConfig {
    pub(crate) id: String,
    pub(crate) item_name: Option<String>,
    pub(crate) row: String,
    pub(crate) col: String,
    pub(crate) x: String,
    pub(crate) y: String,
    pub(crate) z: String,
    #[serde(rename = "type")]
    pub(crate) item_type: String,
    pub(crate) scaled_width_to: String,
    pub(crate) scaled_height_to: String,
    pub(crate) max_width: String,
    pub(crate) max_height: String,
    pub(crate) scale: String,
    pub(crate) rotate: String,
    pub(crate) opacity: String,
    pub(crate) lock: String,
    pub(crate) path: String,
    pub(crate) title: String,
    #[serde(serialize_with = "embedded_json")]
    pub(crate) title_param: TitleConfig,
    pub(crate) sound_file: String,
    #[serde(serialize_with = "control_to_qmap")]
    pub(crate) control_data: ControlData,
}

impl Default for ItemConfig {
    fn default() -> Self {
        Self {
            id: "0".into(),
            item_name: None,
            row: "0".into(),
            col: "0".into(),
            x: "0".into(),
            y: "0".into(),
            z: "1".into(),
            item_type: "115".into(),
            scaled_width_to: Self::KEY_PX.to_string(),
            scaled_height_to: Self::KEY_PX.to_string(),
            max_width: Self::CANVAS_W.to_string(),
            max_height: Self::CANVAS_H.to_string(),
            scale: "1".into(),
            rotate: "0".into(),
            opacity: "100".into(),
            lock: "1".into(),
            path: Default::default(),
            title: Default::default(),
            title_param: Default::default(),
            sound_file: Default::default(),
            control_data: Default::default(),
        }
    }
}

impl ItemConfig {
    pub(crate) const KEY_PX: u32 = 128;
    pub(crate) const TITLE_BAR_PX: u32 = 144;
    pub(crate) const CANVAS_W: u32 = 640;
    pub(crate) const CANVAS_H: u32 = 656;
    pub(crate) const ENCODER_BANNER_W: u32 = 214;
    pub(crate) const ENCODER_BANNER_H: u32 = 142;
    pub(crate) const ENCODER_BANNER_Y: u32 = 0;
    pub(crate) const ENCODER_LEFT_BANNER_X: u32 = 106;
    pub(crate) const ENCODER_RIGHT_BANNER_X: u32 = 320;

    pub(crate) fn key_tile(
        id: u32,
        row: u32,
        col: u32,
        path: String,
        title: String,
        control_data: ControlData,
    ) -> Self {
        Self {
            id: id.to_string(),
            row: row.to_string(),
            col: col.to_string(),
            x: (col * Self::KEY_PX).to_string(),
            y: (row * Self::KEY_PX + Self::TITLE_BAR_PX).to_string(),
            path,
            title,
            control_data,
            ..Default::default()
        }
    }

    pub(crate) fn background(path: String) -> Self {
        Self {
            id: "1000".into(),
            item_name: Some("background".into()),
            z: "0".into(),
            scaled_width_to: Self::CANVAS_W.to_string(),
            scaled_height_to: Self::CANVAS_H.to_string(),
            max_width: Self::CANVAS_W.to_string(),
            max_height: Self::CANVAS_H.to_string(),
            path,
            ..Default::default()
        }
    }

    pub(crate) fn encoder_left(id: u32, path: String, control_data: ControlData) -> Self {
        Self {
            id: id.to_string(),
            item_name: Some(format!("control{}", id)),
            x: Self::ENCODER_LEFT_BANNER_X.to_string(),
            y: Self::ENCODER_BANNER_Y.to_string(),
            z: "11".to_string(),
            scaled_width_to: Self::ENCODER_BANNER_W.to_string(),
            scaled_height_to: Self::ENCODER_BANNER_H.to_string(),
            path,
            control_data,
            ..Default::default()
        }
    }

    pub(crate) fn encoder_right(id: u32, path: String, control_data: ControlData) -> Self {
        Self {
            x: Self::ENCODER_RIGHT_BANNER_X.to_string(),
            ..Self::encoder_left(id, path, control_data)
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub(crate) struct TitleConfig {
    font_family: String,
    font_size: u32,
    font_style: String,
    font_underline: bool,
    show_image: bool,
    show_title: bool,
    title_alignment: &'static str,
    title_color: String,
}

impl Default for TitleConfig {
    fn default() -> Self {
        Self {
            font_family: "Microsoft YaHei".into(),
            font_size: 24,
            font_style: "".into(),
            font_underline: false,
            show_image: true,
            show_title: false,
            title_alignment: "bottom",
            title_color: "#ffffff".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum ControlData {
    Empty,
    Keyboard {
        // type = keyboard
        description: &'static str, // Keyboard
        keycode: u32,
        key_string: String,
    },
    PageSwitch {
        // type = pageSwitch
        description: &'static str, // Page switch
        page_switch_mode: u32,
        jump_to_page: u32,
    },
    Encoder {
        // type = encoder_keyboard
        category: &'static str,           // encoder
        description: &'static str,        // Keyboard
        parent_description: &'static str, // Encoder
        icon_path: String,
        // NOTE: below is all snake_case
        encoder_left_keycode: u32,
        encoder_left_keystring: String, // serialized as _keyString
        encoder_middle_keycode: u32,
        encoder_middle_keystring: String, // serialized as _keyString
        encoder_right_keycode: u32,
        encoder_right_keystring: String, // serialized as _keyString
    },
}

impl Default for ControlData {
    fn default() -> Self {
        Self::empty()
    }
}

impl ControlData {
    pub(crate) fn empty() -> Self {
        Self::Empty
    }

    pub(crate) fn keyboard(keycode: u32, key_string: String) -> Self {
        Self::Keyboard {
            description: "Keyboard",
            keycode,
            key_string,
        }
    }

    pub(crate) fn page_switch(jump_to_page: u32) -> Self {
        Self::PageSwitch {
            description: "Page switch",
            page_switch_mode: 0,
            jump_to_page,
        }
    }

    pub(crate) fn prev_page() -> Self {
        Self::PageSwitch {
            description: "Page switch",
            page_switch_mode: 2,
            jump_to_page: 0,
        }
    }

    pub(crate) fn next_page() -> Self {
        Self::PageSwitch {
            description: "Page switch",
            page_switch_mode: 1,
            jump_to_page: 0,
        }
    }

    pub(crate) fn encoder(
        left: (u32, String),
        middle: (u32, String),
        right: (u32, String),
    ) -> Self {
        Self::Encoder {
            category: "encoder",
            description: "Keyboard",
            parent_description: "Encoder",
            // TODO: investigate
            icon_path: "/static/icon/white/keyboard.png".to_string(),
            encoder_left_keycode: left.0,
            encoder_left_keystring: left.1,
            encoder_middle_keycode: middle.0,
            encoder_middle_keystring: middle.1,
            encoder_right_keycode: right.0,
            encoder_right_keystring: right.1,
        }
    }
}

fn control_to_qmap<S: Serializer>(control_data: &ControlData, s: S) -> Result<S::Ok, S::Error> {
    // convert struct to qmap
    let qmap = match control_data {
        ControlData::Empty => QMapVariant::new(),
        ControlData::Keyboard {
            description,
            keycode,
            key_string,
        } => QMapVariant::from([
            (Some("type".into()), QVariant::string("keyboard")),
            (Some("description".into()), QVariant::string(*description)),
            (Some("keycode".into()), QVariant::Int(*keycode)),
            (Some("keyString".into()), QVariant::string(key_string)),
        ]),
        ControlData::PageSwitch {
            description,
            page_switch_mode,
            jump_to_page,
        } => QMapVariant::from([
            (Some("type".into()), QVariant::string("pageSwitch")),
            (Some("description".into()), QVariant::string(*description)),
            (
                Some("pageSwitchMode".into()),
                QVariant::Int(*page_switch_mode),
            ),
            (Some("jumpToPage".into()), QVariant::Int(*jump_to_page)),
        ]),
        ControlData::Encoder {
            category,
            description,
            parent_description,
            icon_path,
            encoder_left_keycode,
            encoder_left_keystring,
            encoder_middle_keycode,
            encoder_middle_keystring,
            encoder_right_keycode,
            encoder_right_keystring,
        } => QMapVariant::from([
            (Some("type".into()), QVariant::string("encoder_keyboard")),
            (Some("category".into()), QVariant::string(*category)),
            (Some("description".into()), QVariant::string(*description)),
            (Some("iconPath".into()), QVariant::string(icon_path)),
            (
                Some("parentDescription".into()),
                QVariant::string(*parent_description),
            ),
            (
                Some("encoder_left_keycode".into()),
                QVariant::Int(*encoder_left_keycode),
            ),
            (
                Some("encoder_left_keyString".into()),
                QVariant::string(encoder_left_keystring),
            ),
            (
                Some("encoder_middle_keycode".into()),
                QVariant::Int(*encoder_middle_keycode),
            ),
            (
                Some("encoder_middle_keyString".into()),
                QVariant::string(encoder_middle_keystring),
            ),
            (
                Some("encoder_right_keycode".into()),
                QVariant::Int(*encoder_right_keycode),
            ),
            (
                Some("encoder_right_keyString".into()),
                QVariant::string(encoder_right_keystring),
            ),
        ]),
    };
    // encode as base64 in json
    s.serialize_str(BASE64_STANDARD.encode(qmap.encode()).as_str())
}

fn embedded_json<T: Serialize, S: Serializer>(value: &T, s: S) -> Result<S::Ok, S::Error> {
    // spacing between fields, likely unneeded
    let text = JsonFormat::new()
        .comma(", ")
        .unwrap()
        .colon(": ")
        .unwrap()
        .format_to_string(value)
        .unwrap();
    s.serialize_str(text.as_str())
}

#[cfg(test)]
mod test {
    use serde_json::Value;
    use uuid::Uuid;

    use super::*;

    fn sample_theme(background: Option<String>) -> ThemeConfig {
        let pages = [
            Uuid::parse_str("5e6f66fc-aed0-4def-b56b-433b8bf974fe").unwrap(),
            Uuid::parse_str("8c1f6f71-9b09-4dd2-9bb6-67578d900583").unwrap(),
        ];
        let letters = ["ABCDEFGHIJKLMNOPQRS", "TUVWXYZ"];
        let make_letter = |(i, c): (usize, char)| {
            ItemConfig::key_tile(
                i as u32 + 1,
                i as u32 / GRID_COLS,
                i as u32 % GRID_COLS,
                format!("/image/MK20/Alphabet/{}.png", c),
                c.to_string(),
                ControlData::keyboard(0x04 + (c as u32 - 'A' as u32), c.to_string()),
            )
        };
        let make_nav = |i: u32| {
            let path = match i {
                0 => "/image/MK20/Alphabet/nav_back.png",
                _ => "/image/MK20/Alphabet/nav_next.png",
            };
            [ItemConfig::key_tile(
                99,
                GRID_ROWS - 1,
                GRID_COLS - 1,
                path.into(),
                "".into(),
                ControlData::page_switch(i),
            )]
        };
        let encoder_l = ItemConfig::encoder_left(
            101,
            "/image/MK20/Alphabet/encoder_volume.png".to_string(),
            ControlData::encoder(
                (170, "Vol -".to_string()),
                (168, "Mute".to_string()),
                (169, "Vol +".to_string()),
            ),
        );
        let encoder_r = ItemConfig::encoder_right(
            102,
            "/image/MK20/Alphabet/encoder_volume.png".to_string(),
            ControlData::encoder(
                (170, "Vol -".to_string()),
                (168, "Mute".to_string()),
                (169, "Vol +".to_string()),
            ),
        );
        let encoders = || [encoder_l.clone(), encoder_r.clone()];
        let bg = || background.clone().map(ItemConfig::background);
        let letter_items = |i: usize| letters[i].chars().enumerate().map(make_letter);
        let theme = ThemeConfig {
            main: MainConfig {
                current_page: pages[0],
                version: "V3.0".into(),
            },
            pages: vec![
                PageConfig {
                    page_name: pages[0],
                    canvas: CanvasConfig::default(),
                    encoder: EncoderConfig::knobs(),
                    items: letter_items(0)
                        .chain(make_nav(1))
                        .chain(bg())
                        .chain(encoders())
                        .collect(),
                },
                PageConfig {
                    page_name: pages[1],
                    canvas: CanvasConfig::default(),
                    encoder: EncoderConfig::knobs(),
                    items: letter_items(1)
                        .chain(make_nav(0))
                        .chain(bg())
                        .chain(encoders())
                        .collect(),
                },
            ],
        };
        theme
    }

    #[test]
    fn test_theme() {
        let theme = sample_theme(None);
        let data = include_str!("../../res/theme.json");
        assert_eq!(
            serde_json::to_value(&theme).unwrap(),
            serde_json::from_str::<Value>(data).unwrap()
        )
    }
}
