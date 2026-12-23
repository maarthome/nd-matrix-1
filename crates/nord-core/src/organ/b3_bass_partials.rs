//! Partials and drawbar levels of the B3 Bass keys: the tracked captures `bass-real-keys.csv` and
//! `bass-real-levels.csv` (our ARM runs, `tools/arm_bass_real_capture.py`).
//!
//! Research: `docs/research/organ-bass-real-path.md`.

pub(super) const KEYS_CSV: &str = include_str!("../../../../docs/research/data/bass-real-keys.csv");
const LEVELS_CSV: &str = include_str!("../../../../docs/research/data/bass-real-levels.csv");

/// Keys with partials.
pub(super) const FIRST_KEY: usize = 24;
pub(super) const KEY_COUNT: usize = 85;
/// Partials of a key: two of the 16' item, six of the 8' item.
pub(super) const PARTIALS: usize = 8;
/// Entries of the level array of each item.
pub(super) const ENTRIES: [usize; 2] = [2, 6];
/// Drawbar positions.
const POSITIONS: usize = 9;
/// The captured CSV numbers its wheels this much above the ARM.
const CSV_WHEEL: usize = 12;

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Partial {
    pub(super) item: u8,
    pub(super) entry: u8,
    pub(super) wheel: u8,
    pub(super) taper: u8,
}

/// Parts of the level of each entry, per 16' and 8' drawbar position.
#[derive(Debug, Clone, Default)]
pub(super) struct LevelTable {
    base: [u32; 8],
    part: [[[u32; POSITIONS]; 2]; 8],
}

impl LevelTable {
    pub(super) fn parse() -> Self {
        let mut t = Self::default();
        for line in LEVELS_CSV.lines().skip(1) {
            let f: Vec<&str> = line.split(',').collect();
            let (Some(entry), Some(position), Some(level)) = (
                f.first().and_then(|v| v.parse::<usize>().ok()),
                f.get(2).and_then(|v| v.parse::<usize>().ok()),
                f.get(3).and_then(|v| v.parse::<u32>().ok()),
            ) else {
                continue;
            };
            match f[1] {
                "base" => t.base[entry] = level,
                "16" => t.part[entry][0][position] = level,
                _ => t.part[entry][1][position] = level,
            }
        }
        t
    }

    /// Level of the flat entry (`0..2` item 0, `2..8` item 1) at the drawbar positions.
    pub(super) fn level(&self, entry: usize, sixteen: usize, eight: usize) -> u32 {
        self.base[entry] + self.part[entry][0][sixteen] + self.part[entry][1][eight]
    }
}

/// Partials of every key. The taper byte of a partial is its captured 8/8 weight divided by
/// `16 x level` (exact for every row, test `the_tapers_divide_every_captured_weight`).
pub(super) fn parse_keys(levels: &LevelTable) -> Vec<[Partial; PARTIALS]> {
    let mut keys = vec![[Partial::default(); PARTIALS]; KEY_COUNT];
    for line in KEYS_CSV.lines().skip(1) {
        let f: Vec<&str> = line.split(',').collect();
        let num = |i: usize| f.get(i).and_then(|v| v.parse::<usize>().ok());
        let (Some(key), Some(flat), Some(wheel), Some(window)) = (num(0), num(1), num(2), num(4))
        else {
            continue;
        };
        let bits = f
            .get(6)
            .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
            .unwrap_or(0);
        let weight = (f64::from(f32::from_bits(bits)) * f64::from(1u32 << 23)) as u32;
        let item = window - 1;
        keys[key - FIRST_KEY][flat] = Partial {
            item: item as u8,
            entry: (flat - ENTRIES[0] * item) as u8,
            wheel: (wheel - CSV_WHEEL) as u8,
            taper: (weight / (16 * levels.level(flat, 8, 8))) as u8,
        };
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_two_and_six_partials() {
        let keys = parse_keys(&LevelTable::parse());
        assert_eq!(keys.len(), KEY_COUNT);
        for partials in &keys {
            let items: Vec<u8> = partials.iter().map(|p| p.item).collect();
            assert_eq!(items, [0, 0, 1, 1, 1, 1, 1, 1]);
        }
        assert_eq!((keys[12][0].wheel, keys[12][0].taper), (12, 90));
    }

    #[test]
    fn the_levels_add_the_two_drawbar_parts() {
        let t = LevelTable::parse();
        let full: Vec<u32> = (0..PARTIALS).map(|i| t.level(i, 8, 8)).collect();
        assert_eq!(full, [69, 88, 139, 111, 139, 106, 67, 44]);
        assert!((0..PARTIALS).all(|i| t.level(i, 0, 0) == 0));
    }
}
