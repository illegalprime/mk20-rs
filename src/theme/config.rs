use serde::Serialize;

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
    #[serde(rename = "camelCase")]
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
    pub(crate) key_string: String,
}

#[derive(Serialize)]
pub(crate) struct ItemConfig {
    pub(crate) id: String,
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
    pub(crate) title_param: String,
    pub(crate) sound_file: String,
    pub(crate) control_data: ControlData,
}

// TODO: serialize with QDataStream(QMap<String,QVariant>) -> base64
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ControlData {
    Empty,
    Keyboard {
        // type = keyboard
        description: &'static str, // Keyboard
        keycode: u64,
        key_string: String,
    },
    PageSwitch {
        // type = pageSwitch
        description: &'static str, // Page switch
        page_switch_mode: usize,
        jump_to_page: usize,
    },
    Encoder {
        // type = encoder_keyboard
        category: &'static str,           // encoder
        description: &'static str,        // Keyboard
        parent_description: &'static str, // Encoder
        icon_path: String,
        // NOTE: below is all snake_case
        encoder_left_keycode: usize,
        encoder_left_keystring: String, // serialized as _keyString
        encoder_middle_keycode: usize,
        encoder_middle_keystring: String, // serialized as _keyString
        encoder_right_keycode: usize,
        encoder_right_keystring: String, // serialized as _keyString
    },
}

impl ControlData {
    pub(crate) fn empty() -> Self {
        Self::Empty
    }

    pub(crate) fn keyboard(keycode: u64, key_string: String) -> Self {
        Self::Keyboard {
            description: "Keyboard",
            keycode,
            key_string,
        }
    }

    pub(crate) fn page_switch(jump_to_page: usize) -> Self {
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
        icon: String,
        left: (usize, String),
        middle: (usize, String),
        right: (usize, String),
    ) -> Self {
        Self::Encoder {
            category: "encoder",
            description: "Keyboard",
            parent_description: "Encoder",
            icon_path: icon,
            encoder_left_keycode: left.0,
            encoder_left_keystring: left.1,
            encoder_middle_keycode: middle.0,
            encoder_middle_keystring: middle.1,
            encoder_right_keycode: right.0,
            encoder_right_keystring: right.1,
        }
    }
}
