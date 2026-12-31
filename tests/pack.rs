//! `pack_rectangles` against `PACK-1` and the acceptance criteria.

mod common;
#[path = "common/input.rs"]
mod input;

use core::fmt::Debug;
use core::time::Duration;

use common::check_packing;
use input::{Input, any_input, feasible_input};
use proptest::prelude::*;
use rstest::rstest;
use stripnest::{
    Clearance, InvalidInput, Item, PackError, PackOptions, Packing, pack_rectangles,
    shelf_rectangles,
};

const NONE: Clearance = Clearance {
    item: 0,
    edge: 0,
    end: 0,
};

const MIXED_WIDTH: i64 = 600;
const MIXED_CLEARANCE: Clearance = Clearance {
    item: 5,
    edge: 7,
    end: 3,
};

fn fixed(sides: &[(i64, i64)]) -> Vec<Item<()>> {
    let items = sides.iter();
    items.map(|&(w, h)| Item::new((), w, h)).collect()
}

fn turnable(sides: &[(i64, i64)]) -> Vec<Item<()>> {
    let items = fixed(sides).into_iter();
    items.map(|item| item.with_may_turn(true)).collect()
}

/// `count` items with sides from 20 to 219, two of three turnable, from a small integer generator,
/// so that the list is the same on every platform.
fn mixed_items(count: usize) -> Vec<Item<usize>> {
    let mut state = 1_u32;
    let mut side = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        20 + i64::from((state >> 16) % 200)
    };
    let item = |key| Item::new(key, side(), side()).with_may_turn(key % 3 != 0);
    (0..count).map(item).collect()
}

fn pack_mixed(items: &[Item<usize>], options: PackOptions) -> Packing<usize> {
    pack_rectangles(MIXED_WIDTH, items, MIXED_CLEARANCE, options).unwrap()
}

/// FNV-1a over every number of a packing.
fn digest(packing: &Packing<usize>) -> u64 {
    let totals = [packing.strip_length, i64::from(packing.density_ppm)];
    let placements = packing.placements.iter();
    placements
        .flat_map(|p| [p.x, p.y, i64::from(p.rotated)])
        .chain(totals)
        .flat_map(i64::to_le_bytes)
        .fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
        })
}

/// Specification §7: the shelf result is already the shortest.
#[test]
fn worked_example() {
    let clearance = Clearance {
        item: 5_000,
        edge: 5_000,
        end: 5_000,
    };
    let mut items = turnable(&[(250_000, 100_000); 4]);
    items.extend(turnable(&[(120_000, 120_000); 8]));
    let packing = pack_rectangles(560_000, &items, clearance, PackOptions::rounds(200)).unwrap();

    assert_eq!(packing.strip_length, 465_000);
    assert_eq!(packing.density_ppm, 826_421);
    assert_eq!(packing.rounds_completed, 200);
    assert_eq!(check_packing(560_000, &items, clearance, &packing), Ok(()));
}

/// Inputs whose shortest length is known and below the shelf's. The search ends by itself where the
/// total area or the least height of an item proves that length.
#[rstest]
#[case::returns_to_an_earlier_row(fixed(&[(60, 30), (60, 20), (40, 10), (40, 9)]), NONE, 59, 50, false)]
#[case::turns_an_item_that_fits_as_given(turnable(&[(10, 100)]), NONE, 100, 10, true)]
#[case::stands_an_item_up_beside_another(turnable(&[(80, 100), (100, 20)]), NONE, 120, 100, true)]
#[case::keeps_the_clearances(
    turnable(&[(10, 90)]), Clearance { item: 50, edge: 5, end: 7 }, 104, 24, true
)]
fn shorter_than_the_shelf(
    #[case] items: Vec<Item<()>>,
    #[case] clearance: Clearance,
    #[case] shelf_length: i64,
    #[case] shortest: i64,
    #[case] ends_by_itself: bool,
) {
    let shelf = shelf_rectangles(100, &items, clearance).unwrap();
    let packing = pack_rectangles(100, &items, clearance, PackOptions::rounds(10_000)).unwrap();
    assert_eq!(shelf.strip_length, shelf_length);
    assert_eq!(packing.strip_length, shortest);
    assert!(packing.rounds_completed > 0);
    assert_eq!(packing.rounds_completed < 10_000, ends_by_itself);
    assert_eq!(check_packing(100, &items, clearance, &packing), Ok(()));
}

/// A limit that leaves no time or no round gives the shelf result, and so does a shelf that cannot
/// be improved, whatever the limit.
#[rstest]
#[case::no_rounds(mixed_items(30), PackOptions::rounds(0))]
#[case::no_time(mixed_items(30), PackOptions::time(Duration::ZERO))]
#[case::no_time_but_rounds(mixed_items(30), PackOptions::rounds(9).with_time_limit(Duration::ZERO))]
#[case::time_but_no_rounds(mixed_items(30), PackOptions::time(Duration::MAX).with_round_limit(0))]
#[case::already_shortest(vec![Item::new(0, 300, 9); 4], PackOptions::time(Duration::MAX))]
fn shelf_result_without_a_round(#[case] items: Vec<Item<usize>>, #[case] options: PackOptions) {
    let clearance = Clearance { end: 3, ..NONE };
    assert_eq!(
        pack_rectangles(MIXED_WIDTH, &items, clearance, options),
        shelf_rectangles(MIXED_WIDTH, &items, clearance)
    );
}

/// PK-AC-03: the test workflow compares these values on every platform it has.
#[test]
fn same_layout_on_every_platform() {
    let packing = pack_mixed(&mixed_items(8), PackOptions::rounds(50).with_seed(7));
    let placements = packing.placements.iter();
    let layout: Vec<_> = placements.map(|p| (p.x, p.y, p.rotated)).collect();
    let expected = [
        (477, 77, false),
        (7, 3, true),
        (235, 3, true),
        (7, 74, false),
        (344, 3, true),
        (306, 3, false),
        (462, 3, false),
        (276, 3, false),
    ];
    assert_eq!(layout, expected);
}

/// PK-AC-03 on a longer list, by a digest of the whole output.
#[rstest]
#[case(0, 12_306_887_645_795_248_351)]
#[case(1, 9_207_747_749_364_261_958)]
#[case(u64::MAX, 16_440_611_972_461_284_272)]
fn same_digest_on_every_platform(#[case] seed: u64, #[case] expected: u64) {
    let packing = pack_mixed(&mixed_items(120), PackOptions::rounds(100).with_seed(seed));
    assert_eq!(digest(&packing), expected);
}

/// `PACK-1` item 3: the reported rounds, given as a round limit, reproduce a timed result.
#[test]
fn a_timed_result_can_be_reproduced() {
    let items = mixed_items(60);
    let timed = PackOptions::time(Duration::from_millis(30)).with_seed(3);
    let packing = pack_mixed(&items, timed);
    let rounds = PackOptions::rounds(packing.rounds_completed).with_seed(3);
    assert_eq!(pack_mixed(&items, rounds), packing);
}

/// `PACK-1` item 6: 2,000 items give a valid result, also when the time ends within a round.
#[rstest]
#[case::one_round(PackOptions::rounds(1))]
#[case::short_time(PackOptions::time(Duration::from_millis(1)))]
#[case::longer_time(PackOptions::time(Duration::from_millis(200)))]
fn two_thousand_items(#[case] options: PackOptions) {
    let input = (MIXED_WIDTH, mixed_items(2_000), MIXED_CLEARANCE);
    check_against_shelf(&input, options).unwrap();
}

/// PK-AC-04, and every other fault: the same report as the shelf placement.
#[rstest]
#[case::infeasible(
    100, vec![Item::new('a', 90, 1), Item::new('b', 91, 1)], Clearance { edge: 5, ..NONE },
    PackError::Infeasible { index: 1, key: 'b' }
)]
#[case::strip(0, vec![], NONE, PackError::InvalidInput(InvalidInput::StripWidth))]
#[case::clearance(
    1, vec![], Clearance { end: -1, ..NONE }, PackError::InvalidInput(InvalidInput::EndClearance)
)]
#[case::item(
    1, vec![Item::new('a', 1, 0)], NONE,
    PackError::InvalidInput(InvalidInput::ItemHeight { index: 0 })
)]
// PK-AC-10. These four fit a length of i64::MAX, but not row by row.
#[case::shelf_overflow(
    100,
    vec![
        Item::new('a', 60, i64::MAX / 2 + 1), Item::new('b', 60, i64::MAX / 2),
        Item::new('c', 40, 10), Item::new('d', 40, 9),
    ],
    NONE,
    PackError::Overflow
)]
fn faults(
    #[case] strip_width: i64,
    #[case] items: Vec<Item<char>>,
    #[case] clearance: Clearance,
    #[case] error: PackError<char>,
    #[values(PackOptions::rounds(0), PackOptions::rounds(20))] options: PackOptions,
) {
    assert_eq!(
        pack_rectangles(strip_width, &items, clearance, options),
        Err(error)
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
    let options = PackOptions::rounds(u64::MAX);
    let packing = pack_rectangles::<u8>(1, &[], clearance, options).unwrap();
    assert_eq!(packing.placements, []);
    assert_eq!((packing.strip_length, packing.density_ppm), (0, 0));
    assert_eq!(packing.rounds_completed, 0);
}

fn check_against_shelf<K: Clone + PartialEq + Debug>(
    (strip_width, items, clearance): &Input<K>,
    options: PackOptions,
) -> Result<(), TestCaseError> {
    let shelf = shelf_rectangles(*strip_width, items, *clearance);
    let packing = pack_rectangles(*strip_width, items, *clearance, options);
    match (shelf, packing) {
        (Ok(shelf), Ok(packing)) => {
            let checked = check_packing(*strip_width, items, *clearance, &packing);
            prop_assert_eq!(checked, Ok(()));
            prop_assert!(packing.strip_length <= shelf.strip_length);
        }
        (shelf, packing) => prop_assert_eq!(shelf, packing),
    }
    Ok(())
}

/// A few items on a very wide or a very long strip, most of them feasible. The clearance of an item
/// is up to half of the longest strip.
fn huge_input() -> impl Strategy<Value = Input<()>> {
    let largest = prop_oneof![
        Just((i64::MAX, 1_i64 << 40)),
        Just((1_000, i64::MAX / 3)),
        Just((i64::MAX, 9)),
    ];
    let distance = prop_oneof![0_i64..=9, 0..=i64::MAX / 2];
    (largest, distance, 0_i64..=9).prop_flat_map(|((width, height), gap, border)| {
        let item = (1..=width / 2, 1..=height, any::<bool>())
            .prop_map(|(width, height, turn)| Item::new((), width, height).with_may_turn(turn));
        let clearance = Clearance {
            item: gap,
            edge: border,
            end: border,
        };
        let items = prop::collection::vec(item, 1..6);
        (width / 2 + 18..=width, items, Just(clearance))
    })
}

proptest! {
    /// PK-AC-01 and PK-AC-02.
    #[test]
    fn valid_and_never_longer_than_the_shelf(
        input in feasible_input(), seed in any::<u64>(), rounds in 0_u64..40,
    ) {
        check_against_shelf(&input, PackOptions::rounds(rounds).with_seed(seed))?;
    }

    /// PK-AC-10: sums of huge sides neither panic nor wrap.
    #[test]
    fn huge_sizes(input in huge_input(), seed in any::<u64>()) {
        check_against_shelf(&input, PackOptions::rounds(20).with_seed(seed))?;
    }

    /// Any input at all gives the shelf's error or a valid packing.
    #[test]
    fn any_input_is_answered(input in any_input()) {
        check_against_shelf(&input, PackOptions::rounds(5))?;
    }

    /// PK-AC-03 on one platform, and more rounds never make the strip longer.
    #[test]
    fn repeatable_and_never_worse_with_more_rounds(
        (strip_width, items, clearance) in feasible_input(), seed in any::<u64>(),
    ) {
        let pack = |rounds| {
            let options = PackOptions::rounds(rounds).with_seed(seed);
            pack_rectangles(strip_width, &items, clearance, options).unwrap()
        };
        let short = pack(10);
        prop_assert_eq!(&short, &pack(10));
        prop_assert!(pack(25).strip_length <= short.strip_length);
    }
}
