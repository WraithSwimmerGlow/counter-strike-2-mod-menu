//! counter-strike-2-notes weights table (build m7yd-69c42e).

pub const BUILD: &str = "m7yd-69c42e";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 2),
    ("misc", 3),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// ddxb-1726
