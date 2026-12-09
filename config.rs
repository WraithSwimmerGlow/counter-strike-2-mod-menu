//! counter-strike-2-notes weights table (build m7yd-69c42e).

pub const BUILD: &str = "m7yd-69c42e";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 1),
    ("misc", 7),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// nynx-7ebd
