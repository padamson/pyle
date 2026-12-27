//! That every setting of a gate's sliders draws a whole gate. How a gate
//! looks is judged by eye, in its playground.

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

#[test]
fn a_small_mark_is_the_mark_with_no_flutes_or_dentils() {
    let mark = Gate {
        post: 5.0,
        taper: 1.5,
        capital: 0.5,
        flutes: 3,
        flute: 0.5,
        lintel: 5.0,
        dentils: 9,
        overhang: 1.0,
        arch: 0.5,
        gap: 1.0,
        corner: 0.25,
    };
    assert_eq!(
        small(mark),
        Gate {
            post: 5.0,
            taper: 1.5,
            capital: 0.5,
            flutes: 0,
            flute: 0.5,
            lintel: 5.0,
            dentils: 0,
            overhang: 1.0,
            arch: 0.5,
            gap: 1.0,
            corner: 0.25,
        }
    );
}
