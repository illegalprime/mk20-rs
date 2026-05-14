use std::{io::Error, iter::empty};

use ril::{Font, Image, Rgba, TextLayout};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    data::qt::{QMapByteArray, qbytes, qstr},
    theme::{
        config::{self as theme},
        pack::ThemePack,
    },
};

#[derive(Deserialize, Clone)]
pub(crate) struct Config {
    // serial device
    pub(crate) serial: SerialConfig,
    // flags
    pub(crate) use_spotify: Option<bool>,
    // pages
    pub(crate) page_one: PageConfig,
    pub(crate) page_two: Option<PageConfig>,
    pub(crate) page_three: Option<PageConfig>,
    pub(crate) page_four: Option<PageConfig>,
    pub(crate) page_five: Option<PageConfig>,
}

#[derive(Deserialize, Clone)]
pub(crate) struct PageConfig {
    // background
    pub(crate) background: Option<String>,
    // encoders
    pub(crate) left_encoder: EncoderConfig,
    pub(crate) right_encoder: EncoderConfig,
    // tiles
    pub(crate) tiles: [[Option<TileConfig>; 4]; 5],
}

#[derive(Deserialize, Clone)]
pub(crate) struct EncoderConfig {
    pub(crate) label: String,
    pub(crate) cw: u32,
    pub(crate) ccw: u32,
    pub(crate) press: u32,
}

#[derive(Deserialize, Clone)]
pub(crate) struct SerialConfig {
    pub(crate) port: String,
    pub(crate) baud: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub(crate) struct TileConfig {
    pub(crate) label: String,
    pub(crate) exec: TileExec,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(untagged)]
pub(crate) enum TileExec {
    Page(PageControl),
    Key(KeyConfig),
    Action(ActionConfig),
}

#[derive(Debug, Deserialize, Clone)]
pub(crate) enum ActionConfig {
    Spotify(String),
}

#[derive(Debug, Deserialize, Clone)]
pub(crate) struct KeyConfig {
    pub(crate) code: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub(crate) enum PageControl {
    PrevPage,
    NextPage,
    GotoPage(u32),
}

impl Config {
    fn pages(self) -> Vec<PageConfig> {
        vec![self.page_one]
            .into_iter()
            .chain(self.page_two)
            .chain(self.page_three)
            .chain(self.page_four)
            .chain(self.page_five)
            .collect()
    }

    fn make_label(label: &str, w: u32, h: u32) -> Vec<u8> {
        // background
        let mut image = Image::new(w, h, Rgba::transparent());
        // font
        // TODO: control font
        let font =
            Font::open("/Library/Fonts/Arial Unicode.ttf", 72.0).expect("could not find font");
        // text
        let text = TextLayout::new()
            .centered()
            .with_position(w / 2, h / 2)
            .with_basic_text(&font, label, Rgba::white());
        // draw
        image.draw(&text);
        // get bytes
        let mut buf = Vec::new();
        image
            .encode(ril::ImageFormat::Png, &mut buf)
            .expect("could not encode");
        buf
    }

    fn make_tile_label(label: &str) -> Vec<u8> {
        Self::make_label(label, theme::ItemConfig::KEY_PX, theme::ItemConfig::KEY_PX)
    }

    fn make_encoder_label(label: &str) -> Vec<u8> {
        Self::make_label(
            label,
            theme::ItemConfig::ENCODER_BANNER_W,
            theme::ItemConfig::ENCODER_BANNER_H,
        )
    }

    fn make_encoder_left(res: &mut QMapByteArray, cfg: EncoderConfig) -> theme::ItemConfig {
        const ENC_PATH: &'static str = "/image/MK20/mk20rs/encoder_left.png";
        let image = Self::make_encoder_label(&cfg.label);
        res.insert(qstr(ENC_PATH), qbytes(image));
        theme::ItemConfig::encoder_left(
            101,
            ENC_PATH.into(),
            theme::ControlData::encoder(
                (cfg.ccw, "CCW".to_string()),
                (cfg.press, "Press".to_string()),
                (cfg.cw, "CW".to_string()),
            ),
        )
    }

    fn make_encoder_right(res: &mut QMapByteArray, cfg: EncoderConfig) -> theme::ItemConfig {
        const ENC_PATH: &'static str = "/image/MK20/mk20rs/encoder_right.png";
        let image = Self::make_encoder_label(&cfg.label);
        res.insert(qstr(ENC_PATH), qbytes(image));
        theme::ItemConfig::encoder_right(
            102,
            ENC_PATH.into(),
            theme::ControlData::encoder(
                (cfg.ccw, "CCW".to_string()),
                (cfg.press, "Press".to_string()),
                (cfg.cw, "CW".to_string()),
            ),
        )
    }

    fn make_background(res: &mut QMapByteArray, cfg: String) -> Result<theme::ItemConfig, Error> {
        const BG_PATH: &'static str = "/image/MK20/mk20rs/background.png";
        let image = std::fs::read(cfg)?;
        res.insert(qstr(BG_PATH), qbytes(image));
        Ok(theme::ItemConfig::background(BG_PATH.into()))
    }

    fn make_tile(res: &mut QMapByteArray, idx: u32, cfg: TileConfig) -> theme::ItemConfig {
        let tile_path = format!("/image/MK20/mk20rs/tile-{}.png", idx);
        let control_data = match cfg.exec {
            TileExec::Page(PageControl::NextPage) => theme::ControlData::next_page(),
            TileExec::Page(PageControl::PrevPage) => theme::ControlData::prev_page(),
            TileExec::Page(PageControl::GotoPage(i)) => theme::ControlData::page_switch(i),
            TileExec::Key(key) => theme::ControlData::keyboard(key.code, cfg.label.clone()),
            TileExec::Action(_) => theme::ControlData::empty(),
        };
        let image = Self::make_tile_label(&cfg.label);
        res.insert(qstr(tile_path.clone()), qbytes(image));
        theme::ItemConfig::key_tile(
            idx,
            idx % theme::GRID_COLS,
            idx / theme::GRID_COLS,
            tile_path,
            cfg.label,
            control_data,
        )
    }

    fn make_page(
        res: &mut QMapByteArray,
        uuid: Uuid,
        cfg: PageConfig,
    ) -> Result<theme::PageConfig, Error> {
        let encoders = vec![
            Self::make_encoder_left(res, cfg.left_encoder),
            Self::make_encoder_right(res, cfg.right_encoder),
        ];
        let bg = cfg
            .background
            .map(|cfg| Self::make_background(res, cfg))
            .transpose()?;
        let tiles = cfg
            .tiles
            .into_iter()
            .flatten()
            .flatten()
            .enumerate()
            .map(|(idx, tile)| Self::make_tile(res, idx as u32, tile));
        Ok(theme::PageConfig {
            page_name: uuid,
            canvas: theme::CanvasConfig::default(),
            encoder: theme::EncoderConfig::knobs(),
            items: empty().chain(encoders).chain(bg).chain(tiles).collect(),
        })
    }

    pub(crate) fn pack(self) -> Result<ThemePack, Error> {
        let mut resources = QMapByteArray::new();
        let pages = self.pages();
        let pages = pages
            .into_iter()
            .map(|p| Self::make_page(&mut resources, Uuid::new_v4(), p))
            .collect::<Result<Vec<_>, Error>>()?;
        let config = theme::ThemeConfig {
            main: theme::MainConfig {
                current_page: pages[0].page_name,
                version: "V3.0".into(),
            },
            pages,
        };
        Ok(ThemePack { config, resources })
    }
}
