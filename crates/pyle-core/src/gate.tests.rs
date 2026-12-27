//! What each of a gate's settings does to its outline.

use super::*;

/// Two straight posts under a lintel no wider than they are, all square.
const PLAIN: Gate = Gate {
    overhang: 0.0,
    ..Gate::PLAIN
};

/// A setting: its name, its range, how it is given to a gate, and whether
/// the middle of its range is drawn too, as it is for those that share a
/// post's width.
type Setting = (&'static str, RangeInclusive<f64>, fn(&mut Gate, f64), bool);

/// Every setting that is not a count.
const SETTINGS: [Setting; 9] = [
    ("post", Gate::POST, |gate, value| gate.post = value, true),
    ("taper", Gate::TAPER, |gate, value| gate.taper = value, true),
    (
        "capital",
        Gate::CAPITAL,
        |gate, value| gate.capital = value,
        true,
    ),
    (
        "flute",
        Gate::FLUTE,
        |gate, value| gate.flute = value,
        false,
    ),
    (
        "lintel",
        Gate::LINTEL,
        |gate, value| gate.lintel = value,
        false,
    ),
    (
        "overhang",
        Gate::OVERHANG,
        |gate, value| gate.overhang = value,
        false,
    ),
    ("arch", Gate::ARCH, |gate, value| gate.arch = value, true),
    ("gap", Gate::GAP, |gate, value| gate.gap = value, false),
    (
        "corner",
        Gate::CORNER,
        |gate, value| gate.corner = value,
        false,
    ),
];

/// `gate` with one setting at `value`.
fn with(mut gate: Gate, set: fn(&mut Gate, f64), value: f64) -> Gate {
    set(&mut gate, value);
    gate
}

/// Each setting's ends, and its middle where [`SETTINGS`] says so, in every
/// combination, but for a flute's width on a gate with none.
fn every_kind() -> Vec<Gate> {
    let mut gates: Vec<Gate> = [(0, 0), (4, 0), (0, 12), (4, 12)]
        .map(|(flutes, dentils)| Gate {
            flutes,
            dentils,
            ..PLAIN
        })
        .into();
    for (name, range, set, middle) in SETTINGS {
        let (low, high) = range.into_inner();
        let middle = middle.then(|| f64::midpoint(low, high));
        gates = gates
            .into_iter()
            .flat_map(|gate| {
                let idle = name == "flute" && gate.flutes == 0;
                [Some(low), middle, (!idle).then_some(high)]
                    .into_iter()
                    .flatten()
                    .map(move |value| with(gate, set, value))
            })
            .collect();
    }
    gates
}

/// The points an outline goes through, each arc by its end.
fn points(path: &str) -> Vec<(f64, f64)> {
    path.split(['M', 'L', 'A', 'Z'])
        .filter(|command| !command.is_empty())
        .map(|command| {
            let numbers: Vec<f64> = command.split(' ').map(|n| n.parse().unwrap()).collect();
            (numbers[numbers.len() - 2], numbers[numbers.len() - 1])
        })
        .collect()
}

#[test]
fn a_gap_parts_the_lintel_from_the_two_posts() {
    let gate = Gate { gap: 2.0, ..PLAIN };
    assert_eq!(
        gate.path(),
        "M22 2L22 6L2 6L2 2Z\
         M18 8L22 8L22 22L18 22Z\
         M6 8L6 22L2 22L2 8Z"
    );
}

#[test]
fn a_post_with_no_gap_over_it_starts_inside_the_lintel() {
    assert_eq!(
        PLAIN.path(),
        "M22 2L22 6L2 6L2 2Z\
         M18 4L22 4L22 6L22 22L18 22L18 6Z\
         M6 6L6 22L2 22L2 6L2 4L6 4Z"
    );
}

#[test]
fn a_taper_narrows_the_top_of_each_post() {
    let gate = Gate {
        taper: 2.0,
        gap: 2.0,
        ..PLAIN
    };
    assert_eq!(
        gate.path(),
        "M22 2L22 6L2 6L2 2Z\
         M19 8L21 8L22 22L18 22Z\
         M5 8L6 22L2 22L3 8Z"
    );
}

#[test]
fn a_taper_narrows_a_post_by_no_more_than_half() {
    let tapered = |taper| Gate {
        post: 2.0,
        taper,
        ..PLAIN
    };
    assert_eq!(tapered(3.0).path(), tapered(1.0).path());
}

#[test]
fn a_capital_is_a_square_slab_on_a_rounded_cushion() {
    let gate = Gate {
        capital: 1.0,
        gap: 2.0,
        ..PLAIN
    };
    assert_eq!(
        gate.path(),
        "M22 2L22 6L2 6L2 2Z\
         M16 8L22 8L22 9A1 1 0 0 1 21 10L21 10L21 22L17 22L17 10L17 10A1 1 0 0 1 16 9Z\
         M8 9A1 1 0 0 1 7 10L7 10L7 22L3 22L3 10L3 10A1 1 0 0 1 2 9L2 8L8 8Z"
    );
}

#[test]
fn a_capital_within_a_post_s_foot_leaves_the_post_where_it_was() {
    let gate = Gate {
        taper: 2.0,
        capital: 0.5,
        gap: 2.0,
        ..PLAIN
    };
    assert_eq!(
        gate.path(),
        "M22 2L22 6L2 6L2 2Z\
         M18.5 8L21.5 8L21.5 8.5A0.5 0.5 0 0 1 21 9L21 9L22 22\
         L18 22L19 9L19 9A0.5 0.5 0 0 1 18.5 8.5Z\
         M5.5 8.5A0.5 0.5 0 0 1 5 9L5 9L6 22\
         L2 22L3 9L3 9A0.5 0.5 0 0 1 2.5 8.5L2.5 8L5.5 8Z"
    );
}

#[test]
fn flutes_are_round_ended_grooves_with_a_strip_to_each_side() {
    let square = Gate {
        post: 5.0,
        gap: 2.0,
        ..PLAIN
    };
    let gate = Gate {
        flutes: 2,
        ..square
    };
    assert_eq!(
        gate.path(),
        square.path()
            + "M18.5 9A0.5 0.5 0 0 0 18 9.5L18 20.5A0.5 0.5 0 0 0 18.5 21\
               L18.5 21A0.5 0.5 0 0 0 19 20.5L19 9.5A0.5 0.5 0 0 0 18.5 9Z\
               M5.5 9A0.5 0.5 0 0 0 5 9.5L5 20.5A0.5 0.5 0 0 0 5.5 21\
               L5.5 21A0.5 0.5 0 0 0 6 20.5L6 9.5A0.5 0.5 0 0 0 5.5 9Z\
               M20.5 9A0.5 0.5 0 0 0 20 9.5L20 20.5A0.5 0.5 0 0 0 20.5 21\
               L20.5 21A0.5 0.5 0 0 0 21 20.5L21 9.5A0.5 0.5 0 0 0 20.5 9Z\
               M3.5 9A0.5 0.5 0 0 0 3 9.5L3 20.5A0.5 0.5 0 0 0 3.5 21\
               L3.5 21A0.5 0.5 0 0 0 4 20.5L4 9.5A0.5 0.5 0 0 0 3.5 9Z"
    );
}

#[test]
fn a_flute_is_as_many_strips_wide_as_it_is_set_to() {
    let gate = Gate {
        flutes: 1,
        flute: 2.0,
        gap: 2.0,
        ..PLAIN
    };
    let right = gate.path();
    let right = right.split('Z').nth(3).unwrap();
    let across: Vec<f64> = points(right).into_iter().map(|(x, _)| x).collect();
    let (left, right) = (
        across.iter().copied().fold(f64::MAX, f64::min),
        across.iter().copied().fold(f64::MIN, f64::max),
    );
    assert_eq!((left, right), (19.0, 21.0));
}

#[test]
fn flutes_narrow_from_the_foot_to_the_neck_under_the_capital() {
    let gate = Gate {
        post: 6.0,
        taper: 2.0,
        capital: 1.0,
        flutes: 1,
        gap: 2.0,
        ..PLAIN
    };
    // The post is 4 wide at 10, under the capital, and 6 at 22. A third of
    // that, the flute is 1.389 wide at its top, 11, and 1.944 at its foot,
    // 21, and its foot starts to round half its width up its slanted side.
    let foot = "19.945 20.028";
    assert!(gate.path().contains(foot), "{}", gate.path());
}

#[test]
fn flutes_start_under_the_capital_and_the_arch() {
    let tops = |gate: Gate| {
        let path = Gate { flutes: 1, ..gate }.path();
        points(&path.replacen(&gate.path(), "", 1))
            .into_iter()
            .map(|(_, y)| y)
            .fold(f64::MAX, f64::min)
    };
    let capital = Gate {
        capital: 1.0,
        ..PLAIN
    };
    let arch = Gate { arch: 1.0, ..PLAIN };
    assert_eq!((tops(PLAIN), tops(capital), tops(arch)), (7.0, 9.0, 13.0));
}

#[test]
fn flutes_stay_clear_of_a_post_s_rounded_corners() {
    let round = Gate {
        post: 6.0,
        gap: 2.0,
        corner: 3.0,
        ..PLAIN
    };
    let path = Gate { flutes: 1, ..round }.path();
    let flute = path.strip_prefix(&round.path());
    assert_eq!(
        flute,
        Some(
            "M19 12A1 1 0 0 0 18 13L18 18A1 1 0 0 0 19 19\
             L19 19A1 1 0 0 0 20 18L20 13A1 1 0 0 0 19 12Z\
             M5 12A1 1 0 0 0 4 13L4 18A1 1 0 0 0 5 19\
             L5 19A1 1 0 0 0 6 18L6 13A1 1 0 0 0 5 12Z"
        )
    );
}

#[test]
fn a_flute_too_short_for_round_ends_as_wide_as_it_is_rounds_half_its_height() {
    let gate = Gate {
        post: 6.0,
        flutes: 1,
        flute: 4.0,
        lintel: 6.0,
        arch: 1.0,
        gap: 3.0,
        corner: 3.0,
        ..PLAIN
    };
    // It runs from 16, a unit under the arch, to 19, and is 4 wide.
    let left = "M18.5 16A1.5 1.5 0 0 0 17 17.5L17 17.5A1.5 1.5 0 0 0 18.5 19";
    assert!(gate.path().contains(left), "{}", gate.path());
}

#[test]
fn every_flute_runs_down_its_post() {
    let gone: Vec<Gate> = every_kind()
        .into_iter()
        .filter(|gate| gate.flutes > 0)
        .filter(|gate| {
            let path = gate.path();
            let last = path.trim_end_matches('Z').rsplit('Z').next().unwrap();
            let flute = points(last);
            flute[0].1 >= flute[1].1
        })
        .collect();
    assert_eq!(gone, []);
}

#[test]
fn dentils_are_a_row_of_squares_between_a_cornice_and_a_slab() {
    let gate = Gate {
        lintel: 5.0,
        dentils: 5,
        gap: 2.0,
        ..PLAIN
    };
    assert_eq!(
        gate.path(),
        "M22 2L22 3.5L2 3.5L2 2Z\
         M21 5.5L21 7L3 7L3 5.5Z\
         M3 2.75L5 2.75L5 6.25L3 6.25Z\
         M7 2.75L9 2.75L9 6.25L7 6.25Z\
         M11 2.75L13 2.75L13 6.25L11 6.25Z\
         M15 2.75L17 2.75L17 6.25L15 6.25Z\
         M19 2.75L21 2.75L21 6.25L19 6.25Z\
         M17 9L21 9L21 22L17 22Z\
         M7 9L7 22L3 22L3 9Z"
    );
}

#[test]
fn a_post_with_no_gap_under_dentils_starts_inside_the_slab_below_them() {
    let gate = Gate {
        lintel: 5.0,
        dentils: 5,
        ..PLAIN
    };
    // The slab runs from 5.5 to 7, and the row ends in its middle too.
    assert_eq!(
        gate.path().split('Z').nth(7),
        Some("M17 6.25L21 6.25L21 7L21 22L17 22L17 7")
    );
}

#[test]
fn a_cornice_is_rounded_by_no_more_than_half_its_own_height() {
    let gate = Gate {
        lintel: 5.0,
        dentils: 5,
        corner: 3.0,
        ..PLAIN
    };
    assert_eq!(
        gate.path().split('Z').next(),
        Some(
            "M21.25 2A0.75 0.75 0 0 1 22 2.75L22 2.75A0.75 0.75 0 0 1 21.25 3.5\
             L2.75 3.5A0.75 0.75 0 0 1 2 2.75L2 2.75A0.75 0.75 0 0 1 2.75 2"
        )
    );
}

#[test]
fn few_dentils_take_no_more_than_half_the_lintel_s_height() {
    let gate = Gate {
        dentils: 2,
        gap: 2.0,
        ..PLAIN
    };
    assert_eq!(gate.path().split('Z').nth(1), Some("M21 5L21 6L3 6L3 5"));
}

#[test]
fn more_flutes_or_dentils_than_there_can_be_are_drawn_as_the_most() {
    let gate = |flutes, dentils| {
        Gate {
            flutes,
            dentils,
            ..PLAIN
        }
        .path()
    };
    assert_eq!(gate(255, 255), gate(4, 12));
}

#[test]
fn an_overhang_sets_the_posts_in_from_the_lintel_s_ends() {
    let gate = Gate {
        overhang: 2.0,
        gap: 2.0,
        ..PLAIN
    };
    assert_eq!(
        gate.path(),
        "M22 2L22 6L2 6L2 2Z\
         M16 8L20 8L20 22L16 22Z\
         M8 8L8 22L4 22L4 8Z"
    );
}

#[test]
fn a_whole_arch_is_half_a_circle_across_the_opening() {
    let gate = Gate { arch: 1.0, ..PLAIN };
    assert_eq!(
        gate.path(),
        PLAIN.path()
            + "M12 4L20 4L20 12L18 12L18 12A6 6 0 0 0 12 6L12 6Z\
               M12 6L12 6A6 6 0 0 0 6 12L6 12L4 12L4 4L12 4Z"
    );
}

#[test]
fn an_arch_under_a_gap_hangs_from_the_posts() {
    let square = Gate { gap: 2.0, ..PLAIN };
    let gate = Gate {
        arch: 0.5,
        ..square
    };
    assert_eq!(
        gate.path(),
        square.path()
            + "M15 8L20 8L20 11L18 11L18 11A3 3 0 0 0 15 8Z\
               M9 8L9 8A3 3 0 0 0 6 11L6 11L4 11L4 8Z"
    );
}

#[test]
fn a_corner_rounds_every_outer_corner() {
    let gate = Gate {
        overhang: 2.0,
        corner: 1.0,
        ..PLAIN
    };
    assert_eq!(
        gate.path(),
        "M21 2A1 1 0 0 1 22 3L22 5A1 1 0 0 1 21 6L3 6A1 1 0 0 1 2 5L2 3A1 1 0 0 1 3 2Z\
         M16 4L20 4L20 6L20 21A1 1 0 0 1 19 22L17 22A1 1 0 0 1 16 21L16 6Z\
         M8 6L8 21A1 1 0 0 1 7 22L5 22A1 1 0 0 1 4 21L4 6L4 4L8 4Z"
    );
}

#[test]
fn a_lintel_flush_with_its_posts_is_not_rounded_where_they_meet() {
    let gate = Gate {
        corner: 1.0,
        ..PLAIN
    };
    assert_eq!(
        gate.path().split('Z').next(),
        Some("M21 2A1 1 0 0 1 22 3L22 6L2 6L2 3A1 1 0 0 1 3 2")
    );
}

#[test]
fn a_capital_under_a_gap_is_rounded_by_no_more_than_its_height() {
    let gate = Gate {
        capital: 0.5,
        gap: 2.0,
        corner: 1.0,
        ..PLAIN
    };
    assert_eq!(
        gate.path().split('Z').nth(1),
        Some(
            "M17 8.5A0.5 0.5 0 0 1 17.5 8L21.5 8A0.5 0.5 0 0 1 22 8.5\
             L22 8.5A0.5 0.5 0 0 1 21.5 9L21.5 9\
             L21.5 21A1 1 0 0 1 20.5 22L18.5 22A1 1 0 0 1 17.5 21\
             L17.5 9L17.5 9A0.5 0.5 0 0 1 17 8.5"
        )
    );
}

#[test]
fn a_slanted_post_s_foot_is_rounded_to_meet_both_its_sides() {
    let gate = Gate {
        taper: 2.0,
        gap: 2.0,
        corner: 1.0,
        ..PLAIN
    };
    // From 1 up the slant to 1 along the foot, on the circle that meets both.
    let foot = "L21.929 21.003A0.931 0.931 0 0 1 21 22";
    assert!(gate.path().contains(foot), "{}", gate.path());
}

#[test]
fn a_square_corner_between_two_slants_is_rounded_as_any_square_corner_is() {
    let half = 2.0_f64.sqrt();
    let mut path = String::new();
    outline(
        &mut path,
        &[
            (12.0, 2.0, half),
            (22.0, 12.0, 0.0),
            (12.0, 22.0, 0.0),
            (2.0, 12.0, 0.0),
        ],
    );
    assert_eq!(path, "M11 3A1.414 1.414 0 0 1 13 3L22 12L12 22L2 12Z");
}

#[test]
fn a_corner_rounds_no_more_than_half_of_what_it_is_on() {
    let gate = Gate {
        post: 2.0,
        gap: 1.0,
        corner: 3.0,
        ..PLAIN
    };
    assert_eq!(
        gate.path(),
        "M20 2A2 2 0 0 1 22 4L22 4A2 2 0 0 1 20 6L4 6A2 2 0 0 1 2 4L2 4A2 2 0 0 1 4 2Z\
         M20 8A1 1 0 0 1 21 7L21 7A1 1 0 0 1 22 8L22 21A1 1 0 0 1 21 22L21 22A1 1 0 0 1 20 21Z\
         M3 7A1 1 0 0 1 4 8L4 21A1 1 0 0 1 3 22L3 22A1 1 0 0 1 2 21L2 8A1 1 0 0 1 3 7Z"
    );
}

#[test]
fn a_setting_outside_its_range_is_drawn_at_the_nearest_end() {
    let gate = Gate { flutes: 1, ..PLAIN };
    for (name, range, set, _) in SETTINGS {
        let (low, high) = range.into_inner();
        let drawn = |value| with(gate, set, value).path();
        assert_eq!(
            [drawn(low - 1.0), drawn(high + 1.0)],
            [drawn(low), drawn(high)],
            "{name}"
        );
    }
}

#[test]
fn every_gate_stays_in_its_box() {
    let outside: Vec<Gate> = every_kind()
        .into_iter()
        .filter(|gate| {
            let inside = |n: f64| (2.0..=22.0).contains(&n);
            !points(&gate.path())
                .into_iter()
                .all(|(x, y)| inside(x) && inside(y))
        })
        .collect();
    assert_eq!(outside, []);
}

#[test]
fn the_opening_of_every_square_gate_is_2_wide_or_more() {
    let closed: Vec<Gate> = every_kind()
        .into_iter()
        .filter(|gate| gate.arch == 0.0)
        .filter(|gate| {
            points(&gate.path())
                .into_iter()
                .any(|(x, y)| 11.0 < x && x < 13.0 && y > 2.0 + gate.lintel)
        })
        .collect();
    assert_eq!(closed, []);
}

#[test]
fn every_gate_is_the_same_from_either_side() {
    let lopsided: Vec<Gate> = every_kind()
        .into_iter()
        .filter(|gate| {
            let drawn = points(&gate.path());
            // A side can round a thousandth away from the other.
            let near = |a: f64, b: f64| (a - b).abs() < 0.0015;
            !drawn.iter().all(|&(x, y)| {
                drawn
                    .iter()
                    .any(|&(other, at)| near(other, 24.0 - x) && near(at, y))
            })
        })
        .collect();
    assert_eq!(lopsided, []);
}
