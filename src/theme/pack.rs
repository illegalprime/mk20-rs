use crate::{
    data::{
        Encode,
        qt::{QMapByteArray, QMapVariant, QVariant, qbytes, qstr},
    },
    theme::config::{ThemeConfig, sample_theme},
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
    // TODO render images

    let image = include_bytes!("../../res/test.png");

    let mut resources = QMapByteArray::from([
        (qstr("/image/MK20/Alphabet/nav_back.png"), qbytes(image)),
        (qstr("/image/MK20/Alphabet/nav_next.png"), qbytes(image)),
    ]);

    for c in 'A'..'Z' {
        let key = format!("/image/MK20/Alphabet/{}.png", c);
        resources.insert(qstr(key), qbytes(image));
    }

    ThemePack {
        config: sample_theme(),
        resources,
    }
}
