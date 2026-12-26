//! The 8K_control glass collection (a2b25c5), plus the widget's Aurora artwork.
//! See themes/LICENSE and themes/PHOTOS.txt for attribution.
use crate::tr;
use eframe::egui::{Color32, ColorImage, Context, TextureHandle, TextureOptions};

pub struct Theme {
    pub key: &'static str,
    de: &'static str,
    en: &'static str,
    pub main: Color32,
    pub glint: Color32,
    pub focus: f32,
    bytes: &'static [u8],
}

macro_rules! theme {
    ($key:literal,$de:literal,$en:literal,$main:literal,$glint:literal,$focus:literal) => {
        Theme {
            key: $key,
            de: $de,
            en: $en,
            main: rgb($main),
            glint: rgb($glint),
            focus: $focus,
            bytes: include_bytes!(concat!("../themes/", $key, ".jpg")),
        }
    };
}

const fn rgb(code: u32) -> Color32 {
    Color32::from_rgb((code >> 16) as u8, (code >> 8) as u8, code as u8)
}

pub const AURORA: Theme = Theme {
    key: "aurora",
    de: "Polarlicht",
    en: "Aurora",
    main: rgb(0x20746a),
    glint: rgb(0x8056a3),
    focus: 0.45,
    bytes: include_bytes!("../aurora.png"),
};
pub const GLASS: &[Theme] = &[
    theme!("amber", "Bernstein", "Amber", 0x85551a, 0xb5683a, 0.5),
    theme!("ember", "Glut", "Ember", 0x8a3f1e, 0xb0592a, 0.36),
    theme!("rose", "Rosé", "Rose", 0x86485c, 0xb38484, 0.5),
    theme!("amethyst", "Amethyst", "Amethyst", 0x60458c, 0x985478, 0.5),
    theme!("sapphire", "Saphir", "Sapphire", 0x2c5290, 0x3a858c, 0.5),
    theme!("emerald", "Smaragd", "Emerald", 0x20664a, 0x5c9154, 0.5),
    theme!("platinum", "Platin", "Platinum", 0x56606b, 0x8b959e, 0.5),
    theme!("onyx", "Onyx", "Onyx", 0x54555b, 0xad8a4c, 0.4),
    theme!("dunes", "Dünen", "Dunes", 0x87543a, 0x6a6aa6, 0.36),
    theme!("meadow", "Grasland", "Grassland", 0x586427, 0xb08a3c, 0.38),
    theme!("mountains", "Gebirge", "Mountains", 0x66507c, 0xb07a78, 0.4),
    theme!("sea", "Meer", "Sea", 0x1c6068, 0x6aa0a0, 0.36),
    theme!(
        "milky_way",
        "Milchstraße",
        "Milky Way",
        0x42477a,
        0x7a68a0,
        0.5
    ),
    theme!("earth", "Erde", "Earth", 0x345c7c, 0x8b8478, 0.62),
    theme!("nebula", "Rotnebel", "Red Nebula", 0x7c323a, 0xa86a50, 0.5),
    theme!(
        "gold_nebula",
        "Goldnebel",
        "Gold Nebula",
        0x6b5c3c,
        0x6f7fb0,
        0.56
    ),
];

pub fn get(key: &str) -> &'static Theme {
    GLASS
        .iter()
        .chain([&AURORA])
        .find(|t| t.key == key)
        .unwrap_or(&GLASS[4])
}

pub fn sheet(ctx: &Context) -> TextureHandle {
    texture(
        ctx,
        "samples",
        include_bytes!("../themes/samples.jpg"),
        true,
    )
}

fn texture(ctx: &Context, key: &str, bytes: &[u8], encoded: bool) -> TextureHandle {
    let mut image = image::load_from_memory(bytes)
        .expect("embedded wallpaper")
        .into_rgb8();
    if encoded {
        // The original wallpaper shader restores square-root encoded RGB channels.
        for value in image.as_mut() {
            *value = ((u16::from(*value).pow(2) + 127) / 255) as u8;
        }
    }
    ctx.load_texture(
        key,
        ColorImage::from_rgb(
            [image.width() as usize, image.height() as usize],
            image.as_raw(),
        ),
        TextureOptions::LINEAR,
    )
}

impl Theme {
    pub fn name(&self) -> &'static str {
        tr(self.de, self.en)
    }
    pub fn load(&self, ctx: &Context) -> TextureHandle {
        texture(ctx, self.key, self.bytes, self.key != AURORA.key)
    }
    pub fn accents(&self) -> [Color32; 2] {
        if self.key == AURORA.key {
            return [rgb(0x43f1d0), rgb(0xbe97ff)];
        }
        [self.main, self.glint].map(|c| {
            let peak = c.r().max(c.g()).max(c.b()).max(1) as f32;
            let lift = |n: u8| (70. + 185. * n as f32 / peak) as u8;
            Color32::from_rgb(lift(c.r()), lift(c.g()), lift(c.b()))
        })
    }
}

#[test]
fn embedded_themes_are_complete() {
    assert_eq!(GLASS.len(), 16);
    for t in GLASS.iter().chain([&AURORA]) {
        assert_eq!(t.key, get(t.key).key);
        assert!(image::load_from_memory(t.bytes).is_ok());
    }
    assert_eq!(get("unknown").key, "sapphire");
}
