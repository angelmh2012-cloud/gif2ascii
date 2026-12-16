/// Character ramps, ordered from darkest (index 0) to lightest.
pub const PRESETS: &[(&str, &str)] = &[
    ("standard", " .:-=+*#%@"),
    (
        "detailed",
        " .'`^\",:;Il!i><~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$",
    ),
    ("blocks", " \u{2591}\u{2592}\u{2593}\u{2588}"),
    ("minimal", " .oO@"),
];

/// Look up a preset ramp by name.
pub fn preset(name: &str) -> Option<&'static str> {
    PRESETS
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, r)| *r)
}
