use bevy::prelude::*;

pub const OUTLINE_WIDTH: f32 = 3.0;
pub const SHADOW_OFFSET: f32 = 6.0;
pub const PANEL_WIDTH: f32 = 320.0;
pub const PANEL_PADDING: f32 = 16.0;
pub const GRID_GAP: f32 = 28.0;

pub fn bg_base() -> Color {
    Color::srgb_u8(15, 14, 23)
}

pub fn bg_panel() -> Color {
    Color::srgb_u8(26, 26, 46)
}

pub fn bg_panel_light() -> Color {
    Color::srgb_u8(35, 35, 68)
}

pub fn bg_panel_light_hover() -> Color {
    Color::srgb_u8(53, 53, 96)
}

pub fn outline() -> Color {
    Color::srgb_u8(0, 0, 0)
}

pub fn white() -> Color {
    Color::srgb_u8(245, 245, 250)
}

pub fn text_muted() -> Color {
    Color::srgb_u8(184, 194, 204)
}

pub fn hp() -> Color {
    Color::srgb_u8(255, 42, 109)
}

pub fn hp_hover() -> Color {
    Color::srgb_u8(255, 87, 145)
}

pub fn hp_pressed() -> Color {
    Color::srgb_u8(176, 26, 74)
}

pub fn mp() -> Color {
    Color::srgb_u8(5, 217, 232)
}

pub fn mp_hover() -> Color {
    Color::srgb_u8(80, 231, 241)
}

pub fn mp_pressed() -> Color {
    Color::srgb_u8(4, 150, 168)
}

pub fn stamina() -> Color {
    Color::srgb_u8(255, 200, 0)
}

pub fn stamina_pressed() -> Color {
    Color::srgb_u8(196, 144, 0)
}

pub fn gold() -> Color {
    Color::srgb_u8(255, 200, 0)
}

pub fn diamond() -> Color {
    Color::srgb_u8(5, 217, 232)
}

pub fn green() -> Color {
    Color::srgb_u8(57, 255, 20)
}

pub fn rarity_common() -> Color {
    Color::srgb_u8(184, 194, 204)
}

pub fn rarity_rare() -> Color {
    Color::srgb_u8(57, 255, 20)
}

pub fn rarity_epic() -> Color {
    Color::srgb_u8(5, 217, 232)
}

pub fn rarity_legend() -> Color {
    Color::srgb_u8(255, 42, 109)
}

pub fn rarity_myth() -> Color {
    Color::srgb_u8(255, 200, 0)
}

pub fn gloss(alpha: f32) -> Color {
    Color::srgba(1.0, 1.0, 1.0, alpha)
}

pub fn shade(alpha: f32) -> Color {
    Color::srgba(0.0, 0.0, 0.0, alpha)
}

pub fn overlay_scrim() -> Color {
    Color::srgba(0.0, 0.0, 0.0, 0.85)
}

pub fn transparent() -> Color {
    Color::srgba(0.0, 0.0, 0.0, 0.0)
}

pub fn title_font(size: f32) -> TextFont {
    TextFont {
        font_size: size,
        ..default()
    }
}

pub fn body_font(size: f32) -> TextFont {
    TextFont {
        font_size: size,
        ..default()
    }
}

pub fn mono_font(size: f32) -> TextFont {
    TextFont {
        font_size: size,
        ..default()
    }
}
