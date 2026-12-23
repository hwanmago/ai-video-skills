//! A warm lamp in a deep teal night.
use film::theme::{rgb, Palette};
use skia_safe::Color;

pub const NIGHT: Color = rgb(0x06191E);
pub const TEAL: Color = rgb(0x0E3D46);
pub const TEAL_LIGHT: Color = rgb(0x2C7A7B);
pub const DUSK: Color = rgb(0xC9603F);
pub const LAMP: Color = rgb(0xFFB65C);
pub const CREAM: Color = rgb(0xFFF2DA);
pub const INK: Color = rgb(0x0A1214);
pub const TOMATO: Color = rgb(0xE4432B);
pub const TOMATO_DARK: Color = rgb(0x9E2418);
pub const CHEESE: Color = rgb(0xFFC93A);
pub const CHEESE_PALE: Color = rgb(0xFFE48A);
pub const CRUST: Color = rgb(0xE09A47);
pub const CRUST_DARK: Color = rgb(0x9A531F);
pub const CARD: Color = rgb(0xC9995F);
pub const CARD_DARK: Color = rgb(0x7C5530);
pub const BASIL: Color = rgb(0x4E9A52);
pub const OLIVE: Color = rgb(0x2F3A22);
pub const SKIN_A: Color = rgb(0xE3A47A);
pub const SKIN_A_DARK: Color = rgb(0xAF6B4C);
pub const SKIN_B: Color = rgb(0x99603F);
pub const SKIN_B_DARK: Color = rgb(0x633A28);
pub const SLEEVE_A: Color = rgb(0x2C7A7B);
pub const SLEEVE_B: Color = rgb(0xB84A62);
pub const DOG: Color = rgb(0xD9954A);
pub const DOG_DARK: Color = rgb(0x9C5F2A);
pub const DOG_PALE: Color = rgb(0xF6DDB0);
pub const PINK: Color = rgb(0xF27C8A);
pub const PINK_DARK: Color = rgb(0xC24A62);

/// What the shared drawing paints with.
pub const PALETTE: Palette = Palette { paper: NIGHT, ink: INK, cream: CREAM, accent: TOMATO, second: CHEESE, cool: TEAL_LIGHT, blush: PINK, shade: TOMATO_DARK };
