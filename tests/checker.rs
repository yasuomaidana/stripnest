//! The checker must find each kind of fault, or the property tests would prove nothing.

mod common;

use common::{Fault, check_packing};
use rstest::rstest;
use stripnest::{Clearance, Item, Packing, shelf_rectangles};

type Chars = Packing<char>;

const WIDTH: i64 = 100;
const CLEARANCE: Clearance = Clearance {
    item: 5,
    edge: 3,
    end: 4,
};

/// Two items on the first row, at x = 3 and x = 38, and one on the second, at y = 29.
fn items() -> [Item<char>; 3] {
    [
        Item::new('a', 30, 20),
        Item::new('b', 30, 20).with_may_turn(true),
        Item::new('c', 80, 10),
    ]
}

fn valid() -> Chars {
    shelf_rectangles(WIDTH, &items(), CLEARANCE).expect("the input is feasible")
}

#[test]
fn accepts_the_valid_packing() {
    assert_eq!(check_packing(WIDTH, &items(), CLEARANCE, &valid()), Ok(()));
}

#[rstest]
#[case::missing(|p: &mut Chars| { p.placements.pop(); }, Fault::Count)]
#[case::wrong_order(|p: &mut Chars| p.placements.swap(0, 2), Fault::Key(0))]
#[case::forbidden_turn(|p: &mut Chars| p.placements[2].rotated = true, Fault::ForbiddenTurn(2))]
#[case::left_edge(|p: &mut Chars| p.placements[0].x = 2, Fault::Edge(0))]
#[case::right_edge(|p: &mut Chars| p.placements[2].x = 18, Fault::Edge(2))]
#[case::start(|p: &mut Chars| p.placements[0].y = 3, Fault::End(0))]
#[case::end(|p: &mut Chars| p.placements[2].y += 1, Fault::End(2))]
#[case::overlap(|p: &mut Chars| p.placements[1].x = 32, Fault::Overlap(0, 1))]
#[case::beside(|p: &mut Chars| p.placements[1].x = 37, Fault::TooClose(0, 1))]
#[case::above(|p: &mut Chars| p.placements[2].y = 28, Fault::TooClose(0, 2))]
#[case::length(|p: &mut Chars| p.strip_length += 1, Fault::StripLength)]
#[case::density(|p: &mut Chars| p.density_ppm += 1, Fault::Density)]
fn finds_a_fault(#[case] spoil: fn(&mut Chars), #[case] fault: Fault) {
    let mut packing = valid();
    spoil(&mut packing);
    assert_eq!(
        check_packing(WIDTH, &items(), CLEARANCE, &packing),
        Err(fault)
    );
}

/// Corner to corner, a gap of 3 along x and 4 along y is a distance of exactly 5.
#[rstest]
#[case::exact(3, 4, Ok(()))]
#[case::too_close(3, 3, Err(Fault::TooClose(0, 1)))]
fn measures_corners_by_euclidean_distance(
    #[case] gap_x: i64,
    #[case] gap_y: i64,
    #[case] expected: Result<(), Fault>,
) {
    let items = [Item::new(0, 10, 10), Item::new(1, 10, 10)];
    let clearance = Clearance {
        item: 5,
        ..Clearance::default()
    };
    let mut packing = shelf_rectangles(30, &items, clearance).expect("the input is feasible");
    packing.placements[1].x = 10 + gap_x;
    packing.placements[1].y = 10 + gap_y;
    packing.strip_length = 20 + gap_y;
    packing.density_ppm = 277_778; // 200 / (30 × 24)
    assert_eq!(check_packing(30, &items, clearance, &packing), expected);
}

#[test]
fn finds_an_overlap_when_the_clearance_is_zero() {
    let items = [Item::new(0, 10, 10), Item::new(1, 10, 10)];
    let mut packing =
        shelf_rectangles(20, &items, Clearance::default()).expect("the input is feasible");
    packing.placements[1].x = 0;
    assert_eq!(
        check_packing(20, &items, Clearance::default(), &packing),
        Err(Fault::Overlap(0, 1))
    );
}

#[rstest]
#[case::length(|p: &mut Chars| p.strip_length = 1, Fault::StripLength)]
#[case::density(|p: &mut Chars| p.density_ppm = 1, Fault::Density)]
fn finds_wrong_totals_of_an_empty_packing(#[case] spoil: fn(&mut Chars), #[case] fault: Fault) {
    let mut packing: Chars =
        shelf_rectangles(WIDTH, &[], CLEARANCE).expect("no items are feasible");
    spoil(&mut packing);
    assert_eq!(check_packing(WIDTH, &[], CLEARANCE, &packing), Err(fault));
}
