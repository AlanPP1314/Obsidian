//! Bin color schemes matching `ui/wafer_map_bin_colors.py`.

use std::collections::BTreeMap;

pub type Rgb = (u8, u8, u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinColorScheme {
    Default,
    Tableau10,
    Pastel,
    Vivid,
    Warm,
    Cool,
}

pub const DEFAULT_SCHEME: [Rgb; 8] = [
    (46, 204, 64),
    (231, 76, 60),
    (52, 152, 219),
    (241, 196, 15),
    (155, 89, 182),
    (26, 188, 156),
    (230, 126, 34),
    (149, 165, 166),
];

pub const TABLEAU10: [Rgb; 10] = [
    (31, 119, 180),
    (255, 127, 14),
    (44, 160, 44),
    (214, 39, 40),
    (148, 103, 189),
    (140, 86, 75),
    (227, 119, 194),
    (127, 127, 127),
    (188, 189, 34),
    (23, 190, 207),
];

pub const PASTEL: [Rgb; 8] = [
    (255, 179, 186),
    (255, 223, 186),
    (255, 255, 186),
    (186, 255, 201),
    (186, 225, 255),
    (220, 198, 255),
    (255, 198, 236),
    (210, 210, 210),
];

pub const VIVID: [Rgb; 8] = [
    (230, 25, 75),
    (60, 180, 75),
    (255, 225, 25),
    (0, 130, 200),
    (245, 130, 48),
    (145, 30, 180),
    (70, 240, 240),
    (240, 50, 230),
];

pub const WARM: [Rgb; 8] = [
    (255, 99, 71),
    (255, 140, 0),
    (255, 165, 0),
    (255, 215, 0),
    (218, 165, 32),
    (184, 134, 11),
    (205, 92, 92),
    (139, 69, 19),
];

pub const COOL: [Rgb; 8] = [
    (0, 119, 190),
    (0, 150, 199),
    (0, 180, 216),
    (72, 202, 228),
    (144, 224, 239),
    (46, 134, 171),
    (26, 117, 159),
    (22, 138, 173),
];

pub const RESULT_PASS: Rgb = (0, 180, 80);
pub const RESULT_FAIL: Rgb = (220, 60, 60);
pub const RESULT_NA: Rgb = (170, 170, 170);
pub const FALLBACK: Rgb = (180, 180, 180);

pub fn assign_bin_colors(
    bin_summary: &BTreeMap<i32, usize>,
    scheme: BinColorScheme,
) -> BTreeMap<i32, Rgb> {
    let palette: &[Rgb] = match scheme {
        BinColorScheme::Default => &DEFAULT_SCHEME,
        BinColorScheme::Tableau10 => &TABLEAU10,
        BinColorScheme::Pastel => &PASTEL,
        BinColorScheme::Vivid => &VIVID,
        BinColorScheme::Warm => &WARM,
        BinColorScheme::Cool => &COOL,
    };
    bin_summary
        .keys()
        .enumerate()
        .map(|(i, bin)| (*bin, palette[i % palette.len()]))
        .collect()
}
