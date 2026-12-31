//! `shelf_rectangles` against `PACK-1` items 2 and 4 and the acceptance criteria.

mod common;

use common::check_packing;
use proptest::prelude::*;
use rstest::rstest;
use stripnest::{Clearance, InvalidInput, Item, PackError, Packing, shelf_rectangles};

const NONE: Clearance = Clearance {
    item: 0,
    edge: 0,
    end: 0,
};

/// Position and turn of every item, in list order.
fn layout<K>(packing: &Packing<K>) -> Vec<(i64, i64, bool)> {
    let placements = packing.placements.iter();
    placements.map(|p| (p.x, p.y, p.rotated)).collect()
}

fn turnable(width: i64, height: i64) -> Item<()> {
    Item::new((), width, height).with_may_turn(true)
}

/// Specification §7.
#[test]
fn worked_example() {
    let clearance = Clearance {
        item: 5_000,
        edge: 5_000,
        end: 5_000,
    };
    let mut items = vec![Item::new("wide", 250_000, 100_000).with_may_turn(true); 4];
    items.extend(vec![
        Item::new("square", 120_000, 120_000)
            .with_may_turn(true);
        8
    ]);
    let packing = shelf_rectangles(560_000, &items, clearance).unwrap();

    assert_eq!(packing.strip_length, 465_000);
    assert_eq!(packing.density_ppm, 826_421);
    assert_eq!(packing.rounds_completed, 0);
    // The squares are taller, so their two rows come first.
    let squares = [5_000, 130_000, 255_000, 380_000];
    let expected: Vec<_> = [(5_000, 255_000), (260_000, 255_000)]
        .into_iter()
        .chain([(5_000, 360_000), (260_000, 360_000)])
        .chain(squares.map(|x| (x, 5_000)))
        .chain(squares.map(|x| (x, 130_000)))
        .map(|(x, y)| (x, y, false))
        .collect();
    assert_eq!(layout(&packing), expected);
    assert_eq!(check_packing(560_000, &items, clearance, &packing), Ok(()));
}

#[rstest]
#[case::tallest_first_and_ties_in_list_order(
    100,
    vec![Item::new((), 60, 10), Item::new((), 30, 20), Item::new((), 30, 20)],
    vec![(0, 20, false), (0, 0, false), (30, 0, false)]
)]
#[case::exact_fit_stays_on_the_row(
    100,
    vec![Item::new((), 50, 10); 2],
    vec![(0, 0, false), (50, 0, false)]
)]
#[case::one_unit_too_wide_starts_a_row(
    100,
    vec![Item::new((), 50, 10), Item::new((), 51, 10)],
    vec![(0, 0, false), (0, 10, false)]
)]
#[case::never_returns_to_an_earlier_row(
    100,
    vec![Item::new((), 60, 30), Item::new((), 60, 20), Item::new((), 40, 10), Item::new((), 40, 9)],
    vec![(0, 0, false), (0, 30, false), (60, 30, false), (0, 50, false)]
)]
#[case::not_turned_when_it_fits_as_given(
    100, vec![turnable(100, 10), turnable(10, 100)],
    vec![(0, 100, false), (0, 0, false)]
)]
#[case::turned_when_it_does_not_fit_and_sorted_by_the_new_height(
    100,
    vec![Item::new((), 20, 90), turnable(101, 10)],
    vec![(10, 0, false), (0, 0, true)]
)]
fn row_rules(
    #[case] strip_width: i64,
    #[case] items: Vec<Item<()>>,
    #[case] expected: Vec<(i64, i64, bool)>,
) {
    let packing = shelf_rectangles(strip_width, &items, NONE).unwrap();
    assert_eq!(layout(&packing), expected);
    assert_eq!(check_packing(strip_width, &items, NONE, &packing), Ok(()));
}

/// The row test counts the item clearance once per gap and both edge clearances.
#[rstest]
#[case::exact(31, vec![(3, 4), (18, 4)])]
#[case::one_unit_short(30, vec![(3, 4), (3, 19)])]
fn clearances_in_the_row_test(#[case] strip_width: i64, #[case] expected: Vec<(i64, i64)>) {
    let clearance = Clearance {
        item: 5,
        edge: 3,
        end: 4,
    };
    let items = [Item::new((), 10, 10); 2];
    let packing = shelf_rectangles(strip_width, &items, clearance).unwrap();
    let corners: Vec<_> = packing.placements.iter().map(|p| (p.x, p.y)).collect();
    assert_eq!(corners, expected);
}

/// PK-AC-04. Keys repeat on purpose: the index tells the items apart.
#[rstest]
#[case::too_wide(vec![Item::new('a', 90, 1), Item::new('b', 91, 1)], 1, 'b')]
#[case::turn_does_not_help(vec![Item::new('a', 91, 91).with_may_turn(true)], 0, 'a')]
#[case::turn_not_allowed(vec![Item::new('a', 91, 1)], 0, 'a')]
#[case::first_of_several(
    vec![Item::new('a', 1, 1), Item::new('a', 95, 1), Item::new('b', 99, 200)], 1, 'a'
)]
fn infeasible_item_is_named(
    #[case] items: Vec<Item<char>>,
    #[case] index: usize,
    #[case] key: char,
) {
    let clearance = Clearance { edge: 5, ..NONE };
    assert_eq!(
        shelf_rectangles(100, &items, clearance),
        Err(PackError::Infeasible { index, key })
    );
}

#[rstest]
#[case::zero_width_strip(0, NONE, InvalidInput::StripWidth)]
#[case::negative_strip(i64::MIN, NONE, InvalidInput::StripWidth)]
#[case::item_clearance(10, Clearance { item: -1, ..NONE }, InvalidInput::ItemClearance)]
#[case::edge_clearance(10, Clearance { edge: -1, ..NONE }, InvalidInput::EdgeClearance)]
#[case::end_clearance(10, Clearance { end: i64::MIN, ..NONE }, InvalidInput::EndClearance)]
#[case::strip_before_clearance(0, Clearance { item: -1, ..NONE }, InvalidInput::StripWidth)]
fn invalid_strip_or_clearance(
    #[case] strip_width: i64,
    #[case] clearance: Clearance,
    #[case] reason: InvalidInput,
    #[values(vec![], vec![Item::new(0, 1, 1)], vec![Item::new(0, 0, 0)])] items: Vec<Item<u8>>,
) {
    assert_eq!(
        shelf_rectangles(strip_width, &items, clearance),
        Err(PackError::InvalidInput(reason))
    );
}

#[rstest]
#[case::zero_width(vec![Item::new(0, 1, 1), Item::new(0, 0, 1)], InvalidInput::ItemWidth { index: 1 })]
#[case::negative_height(vec![Item::new(0, 1, i64::MIN)], InvalidInput::ItemHeight { index: 0 })]
#[case::width_before_height(vec![Item::new(0, -1, -1)], InvalidInput::ItemWidth { index: 0 })]
#[case::first_in_list(
    vec![Item::new(0, 1, 0), Item::new(0, 0, 1)], InvalidInput::ItemHeight { index: 0 }
)]
#[case::before_an_earlier_infeasible_item(
    vec![Item::new(0, 11, 1), Item::new(0, 1, 0)], InvalidInput::ItemHeight { index: 1 }
)]
fn invalid_item(#[case] items: Vec<Item<u8>>, #[case] reason: InvalidInput) {
    assert_eq!(
        shelf_rectangles(10, &items, NONE),
        Err(PackError::InvalidInput(reason))
    );
}

/// PK-AC-09, also when the edge clearances leave no usable width.
#[rstest]
fn empty_list(#[values(0, 7, i64::MAX)] distance: i64) {
    let clearance = Clearance {
        item: distance,
        edge: distance,
        end: distance,
    };
    let packing = shelf_rectangles::<u8>(1, &[], clearance).unwrap();
    assert_eq!(packing.placements, []);
    assert_eq!((packing.strip_length, packing.density_ppm), (0, 0));
    assert_eq!(packing.rounds_completed, 0);
}

/// PK-AC-10: the largest results that fit, and the smallest that do not. `Ok` holds the length.
#[rstest]
#[case::longest(1, vec![(1, i64::MAX)], NONE, Ok(i64::MAX))]
#[case::end_clearance_too_much(
    1, vec![(1, i64::MAX)], Clearance { end: 1, ..NONE }, Err(PackError::Overflow)
)]
#[case::two_rows_fit(1, vec![(1, i64::MAX - 1), (1, 1)], NONE, Ok(i64::MAX))]
#[case::two_rows_do_not(1, vec![(1, i64::MAX), (1, 1)], NONE, Err(PackError::Overflow))]
#[case::clearance_between_rows(
    1, vec![(1, 1), (1, 1)], Clearance { item: i64::MAX - 2, ..NONE }, Ok(i64::MAX)
)]
#[case::clearance_between_rows_too_much(
    1, vec![(1, 1), (1, 1)], Clearance { item: i64::MAX - 1, ..NONE }, Err(PackError::Overflow)
)]
#[case::one_item_needs_no_item_clearance(
    1, vec![(1, 1)], Clearance { item: i64::MAX, ..NONE }, Ok(1)
)]
#[case::widest_row(i64::MAX, vec![(i64::MAX - 1, 1), (1, 1)], NONE, Ok(1))]
#[case::row_sum_past_64_bits(i64::MAX, vec![(i64::MAX, 1), (i64::MAX, 1)], NONE, Ok(2))]
#[case::edge_clearance_is_infeasible(
    i64::MAX, vec![(1, 1)], Clearance { edge: i64::MAX, ..NONE },
    Err(PackError::Infeasible { index: 0, key: () })
)]
#[case::all_largest(
    i64::MAX, vec![(i64::MAX, i64::MAX); 9], NONE, Err(PackError::Overflow)
)]
// Documented limit of the density: the item area times 1,000,000 must fit in an i128.
#[case::area_at_the_density_limit(
    i64::MAX, vec![(i64::MAX, 18_446_744_073_709)], NONE, Ok(18_446_744_073_709)
)]
#[case::area_past_the_density_limit(
    i64::MAX, vec![(i64::MAX, 18_446_744_073_710)], NONE, Err(PackError::Overflow)
)]
fn limits(
    #[case] strip_width: i64,
    #[case] sides: Vec<(i64, i64)>,
    #[case] clearance: Clearance,
    #[case] expected: Result<i64, PackError<()>>,
) {
    let items: Vec<_> = sides
        .into_iter()
        .map(|(width, height)| Item::new((), width, height))
        .collect();
    let packing = shelf_rectangles(strip_width, &items, clearance);
    assert_eq!(packing.map(|p| p.strip_length), expected);
}

/// One item of height 1 on a strip of length 1, so the density is its width over the strip's.
#[rstest]
#[case::full(7, 7, 1_000_000)]
#[case::rounds_down(1, 3, 333_333)]
#[case::rounds_up(2, 3, 666_667)]
#[case::tie_to_even_below(1, 2_000_000, 0)]
#[case::tie_to_even_above(3, 2_000_000, 2)]
#[case::next_tie_to_even_below(5, 2_000_000, 2)]
fn density_rounding(#[case] width: i64, #[case] strip_width: i64, #[case] ppm: u32) {
    let packing = shelf_rectangles(strip_width, &[Item::new((), width, 1)], NONE).unwrap();
    assert_eq!(packing.density_ppm, ppm);
}

#[rstest]
#[case(
    PackError::InvalidInput(InvalidInput::StripWidth),
    "invalid input: the strip width is not positive"
)]
#[case(
    PackError::InvalidInput(InvalidInput::ItemClearance),
    "invalid input: the item clearance is negative"
)]
#[case(
    PackError::InvalidInput(InvalidInput::EdgeClearance),
    "invalid input: the edge clearance is negative"
)]
#[case(
    PackError::InvalidInput(InvalidInput::EndClearance),
    "invalid input: the end clearance is negative"
)]
#[case(
    PackError::InvalidInput(InvalidInput::ItemWidth { index: 2 }),
    "invalid input: the width of item 2 is not positive"
)]
#[case(
    PackError::InvalidInput(InvalidInput::ItemHeight { index: 3 }),
    "invalid input: the height of item 3 is not positive"
)]
#[case(PackError::Infeasible { index: 4, key: 'k' }, "item 4 does not fit the width of the strip")]
#[case(PackError::Overflow, "a result does not fit its integer type")]
fn error_messages(#[case] error: PackError<char>, #[case] message: &str) {
    let error: Box<dyn std::error::Error> = Box::new(error);
    assert_eq!(error.to_string(), message);
}

/// PK-AC-08: the sources of the crate, and so its public types, name no floating-point type.
#[test]
fn no_floating_point_type() {
    let sources = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let mut files = 0;
    for entry in std::fs::read_dir(sources).unwrap() {
        let path = entry.unwrap().path();
        assert!(path.is_file(), "{path:?}: extend this test to directories");
        let source = std::fs::read_to_string(&path).unwrap();
        for name in ["f16", "f32", "f64", "f128"] {
            assert!(!source.contains(name), "{path:?} names {name}");
        }
        files += 1;
    }
    assert!(files > 0);
}

/// A feasible input: at least one side of every item fits the usable width, and an item that needs
/// the turn may turn. `unit` scales all lengths, up to sizes far beyond 32 bits.
fn feasible_input() -> impl Strategy<Value = (i64, Vec<Item<usize>>, Clearance)> {
    let distances = (0_i64..=20, 0_i64..=20, 0_i64..=20);
    let unit = prop_oneof![Just(1_i64), Just(1_000), Just(1_000_000_007)];
    (1_i64..=300, distances, unit).prop_flat_map(|(usable, (item, edge, end), unit)| {
        let clearance = Clearance {
            item: item * unit,
            edge: edge * unit,
            end: end * unit,
        };
        let sides = (1..=usable, 1_i64..=400, any::<bool>(), any::<bool>());
        let items = prop::collection::vec(sides, 0..40).prop_map(move |list| {
            let item = |(key, (fitting, other, swap, may_turn))| {
                if swap && (may_turn || other <= usable) {
                    Item::new(key, other * unit, fitting * unit).with_may_turn(may_turn)
                } else {
                    Item::new(key, fitting * unit, other * unit).with_may_turn(may_turn)
                }
            };
            list.into_iter().enumerate().map(item).collect()
        });
        (Just((usable + 2 * edge) * unit), items, Just(clearance))
    })
}

proptest! {
    /// PK-AC-01 on the shelf result, with the independent checker.
    #[test]
    fn shelf_is_valid((strip_width, items, clearance) in feasible_input()) {
        let packing = shelf_rectangles(strip_width, &items, clearance).unwrap();
        prop_assert_eq!(check_packing(strip_width, &items, clearance, &packing), Ok(()));
        prop_assert_eq!(packing.rounds_completed, 0);
    }

    /// Any input at all gives an answer without a panic, and an answer that is given is valid.
    #[test]
    fn any_input_is_answered(
        strip_width in any::<i64>(),
        sides in prop::collection::vec((any::<i64>(), any::<i64>(), any::<bool>()), 0..6),
        (item, edge, end) in any::<(i64, i64, i64)>(),
    ) {
        let items: Vec<_> = sides
            .into_iter()
            .map(|(width, height, may_turn)| Item::new((), width, height).with_may_turn(may_turn))
            .collect();
        let clearance = Clearance { item, edge, end };
        if let Ok(packing) = shelf_rectangles(strip_width, &items, clearance) {
            prop_assert_eq!(check_packing(strip_width, &items, clearance, &packing), Ok(()));
        }
    }
}
