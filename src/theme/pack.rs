use ril::{Font, Image, Rgba, TextLayout};

use crate::{
    data::{
        Encode,
        qt::{QMapByteArray, QMapVariant, QVariant, qbytes, qstr},
    },
    theme::config::{ItemConfig, ThemeConfig, sample_theme},
};

pub(crate) struct ThemePack {
    pub(crate) config: ThemeConfig,
    pub(crate) resources: QMapByteArray,
}

impl ThemePack {
    fn empty_macro() -> [u8; 68] {
        let mut out = [0u8; 68];
        out[3] = 16;
        out
    }

    fn json_config(&self) -> String {
        let txt = serde_json::to_string_pretty(&self.config);
        txt.expect("json encoding error") + "\n"
    }
}

impl Encode for ThemePack {
    fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();

        // 1. header
        out.extend(
            QMapVariant::from([
                (qstr("language"), QVariant::Int(0)),
                (qstr("keyMacro"), QVariant::Null),
                (qstr("keyMacroValue"), QVariant::bytes(Self::empty_macro())),
            ])
            .encode(),
        );

        // 2. empty map
        out.extend(0u32.to_be_bytes());

        // 3. json theme config
        let json = self.json_config();
        out.extend((json.as_bytes().len() as u32).to_be_bytes());
        out.extend(json.as_bytes());

        // 4. resource map
        out.extend(self.resources.encode());

        // 5. footer
        out.extend(0u32.to_be_bytes());

        out
    }
}

pub(crate) fn sample_pack() -> ThemePack {
    let make_image = |c: &str, w: u32, h: u32| {
        // background
        let mut image = Image::new(w, h, Rgba::transparent());
        // font
        let font =
            Font::open("/Library/Fonts/Arial Unicode.ttf", 72.0).expect("could not find font");
        // text
        let text = TextLayout::new()
            .centered()
            .with_position(w / 2, h / 2)
            .with_basic_text(&font, c, Rgba::white());
        // draw
        image.draw(&text);
        // get bytes
        let mut buf = Vec::new();
        image
            .encode(ril::ImageFormat::Png, &mut buf)
            .expect("could not encode");
        buf
    };
    let make_tile = |c: &str| make_image(c, ItemConfig::KEY_PX, ItemConfig::KEY_PX);
    let make_encoder = |c: &str| {
        make_image(
            c,
            ItemConfig::ENCODER_BANNER_W,
            ItemConfig::ENCODER_BANNER_H,
        )
    };

    let mut resources = QMapByteArray::from([
        (
            qstr("/image/MK20/Alphabet/nav_back.png"),
            qbytes(make_tile("←")),
        ),
        (
            qstr("/image/MK20/Alphabet/nav_next.png"),
            qbytes(make_tile("→")),
        ),
        (
            qstr("/image/MK20/Alphabet/encoder_volume.png"),
            qbytes(make_encoder("- vol +")),
        ),
    ]);

    for c in 'A'..='Z' {
        let key = format!("/image/MK20/Alphabet/{}.png", c);
        resources.insert(qstr(key), qbytes(make_tile(&c.to_string())));
    }

    let bg = include_bytes!("../../res/cat.png");
    let bg_path = "/image/MK20/Alphabet/background.png".to_string();
    resources.insert(qstr(bg_path.clone()), qbytes(bg));

    ThemePack {
        config: sample_theme(Some(bg_path)),
        resources,
    }
}
