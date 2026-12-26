//! The cabinet equations against the typed steps they replace: the whole machine, after the same
//! run from the same state.
//!
//! VERIFIED: registers with their tags, pointers, flags and every memory word are equal, for the
//! two boot contexts and for other tap and section counts, single precision and 40 bit.

use super::fw_ext40::{Fp, E40};
use super::fw_leslie_core::Core;

/// The state pointer words of the two cabinet contexts and their signal blocks.
const CONTEXTS: [(u32, u32); 2] = [(0xB2F2A, 0xB4850), (0xB2F2C, 0xB4C7C)];

fn state<F: Fp>(c: &Core<F>) -> String {
    format!(
        "{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}",
        c.rg, c.i, c.m, c.l, c.b, c.an, c.az, c.tf, c.mem
    )
}

fn compare<F: Fp>(taps: Option<u32>, sections: Option<u32>) {
    let mut typed = Core::<F>::new();
    for k in 0..300 {
        let x = 0.3 * (k as f32 * 0.31).sin();
        typed.call([x, 0.5 * x, -x, 0.1]);
    }
    let mut eq = typed.clone();
    for round in 0..40 {
        let (pointer, block) = CONTEXTS[round % 2];
        for c in [&mut typed, &mut eq] {
            let st = c.rd(pointer);
            if let Some(v) = taps {
                c.wr(st.wrapping_sub(23), v);
            }
            if let Some(v) = sections {
                c.wr(st.wrapping_sub(29), v);
            }
            for k in 0..4 {
                let v = 0.2 * ((round * 4 + k) as f32 * 0.7).sin();
                c.wr(block + k as u32, v.to_bits());
            }
            (c.i[0], c.i[1]) = (block, st);
            (c.m[0], c.m[2], c.m[9]) = (0, 2, 1);
        }
        typed.typed_callee();
        eq.cabinet();
        assert!(
            state(&typed) == state(&eq),
            "round {round}, taps {taps:?}, sections {sections:?}"
        );
    }
}

#[test]
fn the_cabinet_equations_keep_the_state_of_the_typed_steps() {
    compare::<f32>(None, None);
    compare::<E40>(None, None);
}

#[test]
fn they_keep_it_for_other_tap_and_section_counts() {
    // the words hold the count plus one
    for (taps, sections) in [(1, 2), (2, 3), (8, 5), (65, 2)] {
        compare::<f32>(Some(taps), Some(sections));
    }
    compare::<E40>(Some(4), Some(4));
}

/// Random words for everything the rotor equations read (phase, limit and gate words, depth,
/// counter and delay coefficients), so both clamp branches and non zero smoothing run.
fn scramble_rotor<F: Fp>(c: &mut Core<F>, seed: &mut u32) {
    let mut next = || {
        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        *seed
    };
    for a in [0xB2F21, 0xB2F23, 0xB2F25, 0xB2F27] {
        for k in 0..2 {
            let w = next();
            c.wr(a + k, w);
        }
    }
    for k in 0..2 {
        let gate = next() >> 30;
        c.wr(0xB2F1F + k, gate);
    }
    let (i0, i1) = (c.rd(0xB4CB4), c.rd(0xB4CB5));
    for a in (38..42)
        .map(|k| i0 + k)
        .chain([11, 12, 7, 9, 6].map(|k| i1 - k))
    {
        let v = (next() >> 16) as f32 / 4_096.0 - 8.0;
        c.wr(a, v.to_bits());
    }
    for a in (32..36).map(|k| i0 + k).chain([i1 - 13]) {
        let w = next() >> 8;
        c.wr(a, w);
    }
}

fn rotor_matches_the_tagged_steps<F: Fp>() {
    let (mut gen, mut eq) = (Core::<F>::new(), Core::<F>::new());
    gen.native = false;
    let (mut s1, mut s2) = (41, 41);
    for k in 0..400 {
        scramble_rotor(&mut gen, &mut s1);
        scramble_rotor(&mut eq, &mut s2);
        let x = 0.1 * (k as f32 * 0.3).sin();
        let (a, b) = (gen.call([x; 4]), eq.call([x; 4]));
        assert_eq!(a.map(f32::to_bits), b.map(f32::to_bits), "call {k}");
        assert!(state(&gen) == state(&eq), "state after call {k}");
    }
}

#[test]
fn the_rotor_equations_keep_the_state_with_random_rotor_words() {
    rotor_matches_the_tagged_steps::<f32>();
}

#[test]
fn the_rotor_equations_keep_the_state_with_random_rotor_words_40_bit() {
    rotor_matches_the_tagged_steps::<E40>();
}

/// Replaces every word that holds an ordinary float (coefficients, gains, limits, filter states,
/// fractions) with a random one. Pointers, lengths and counters are small integers and stay.
fn scramble_floats<F: Fp>(c: &mut Core<F>, seed: &mut u32) {
    for (base, len, off) in c.win {
        for k in 0..len {
            let w = c.mem[(off + k) as usize];
            let exponent = (w >> 23) & 0xFF;
            if (64..=140).contains(&exponent) {
                *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let v = (*seed >> 8) as f32 / 16_777_216.0 * 1.8 - 0.9;
                c.wr(base + k, v.to_bits());
            }
        }
    }
}

fn scrambled_coefficients_match<F: Fp>(loud: f32) {
    let (mut gen, mut eq) = (Core::<F>::new(), Core::<F>::new());
    gen.native = false;
    let (mut s1, mut s2) = (7, 7);
    let mut x = 0x1234_5678u32;
    for k in 0..600 {
        if k % 25 == 0 {
            scramble_floats(&mut gen, &mut s1);
            scramble_floats(&mut eq, &mut s2);
        }
        let row = [0; 4].map(|_| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((x >> 8) as f32 / 16_777_216.0 - 0.5) * loud
        });
        let (a, b) = (gen.call(row), eq.call(row));
        assert_eq!(a.map(f32::to_bits), b.map(f32::to_bits), "call {k}");
        assert!(state(&gen) == state(&eq), "state after call {k}");
    }
}

#[test]
fn the_equations_keep_the_state_with_random_coefficients_and_loud_input() {
    scrambled_coefficients_match::<f32>(1.6);
    scrambled_coefficients_match::<f32>(40.0);
}

#[test]
fn the_equations_keep_the_state_with_random_coefficients_40_bit() {
    scrambled_coefficients_match::<E40>(12.0);
}
