use proptest::prelude::*;
use std::time::Duration;
use stripnest::{
    Clearance, InvalidInput, Item, PackError, PackOptions, Point, PolygonItem, pack_polygons,
    pack_rectangles, rectangular_mask,
};

const L: &[Point] = &[(0, 0), (6, 0), (6, 2), (2, 2), (2, 6), (0, 6)];
const NONE: Clearance = Clearance {
    item: 0,
    edge: 0,
    end: 0,
};
const ONCE: PackOptions = PackOptions::rounds(1);

#[test]
fn exact_fit_in_concavity() {
    let square = rectangular_mask(4, 4, 0).unwrap();
    let items = [PolygonItem::new(1, L), PolygonItem::new(1, &square)];
    let shelf = pack_polygons(6, &items, NONE, PackOptions::rounds(0)).unwrap();
    assert_eq!((shelf.strip_length, shelf.density_ppm), (10, 600_000));
    let result = pack_polygons(6, &items, NONE, ONCE).unwrap();
    assert_eq!((result.strip_length, result.density_ppm), (6, 1_000_000));
    assert_eq!(
        items[1]
            .place_path(1, &result.placements[1], &square)
            .unwrap(),
        [(2, 2), (6, 2), (6, 6), (2, 6)]
    );
}

#[test]
fn opposite_triangles_share_diagonal() {
    let items = [
        PolygonItem::new(0, &[(0, 0), (5, 0), (0, 5)]),
        PolygonItem::new(1, &[(5, 5), (5, 0), (0, 5)]),
    ];
    let packed = pack_polygons(5, &items, NONE, ONCE).unwrap();
    assert_eq!((packed.strip_length, packed.density_ppm), (5, 1_000_000));
    let gap = pack_polygons(5, &items, Clearance { item: 1, ..NONE }, ONCE).unwrap();
    assert!(gap.strip_length >= 7);
    assert_eq!(
        pack_polygons(5, &items[..1], NONE, ONCE)
            .unwrap()
            .density_ppm,
        500_000
    );
}

#[test]
fn knife_margin_and_artwork_rotate_together() {
    let knife = rectangular_mask(8, 3, 1).unwrap();
    let item = PolygonItem::new("logo", &knife).with_may_turn(true);
    let packing = pack_polygons(
        9,
        &[item],
        Clearance {
            item: 1,
            edge: 2,
            end: 3,
        },
        ONCE,
    )
    .unwrap();
    let p = &packing.placements[0];
    assert!(p.turned);
    assert_eq!(packing.strip_length, 16);
    assert_eq!(
        item.place_path(0, p, &knife).unwrap(),
        [(7, 3), (7, 13), (2, 13), (2, 3)]
    );
    assert_eq!(
        item.place_path(0, p, &[(0, 0), (8, 3)]).unwrap(),
        [(6, 4), (3, 12)]
    );
    assert_eq!(
        item.place_path(0, p, &[(i64::MAX, 0)]),
        Err(PackError::Overflow)
    );
    for args in [(0, 1, 0), (1, -1, 0), (1, 1, -1), (i64::MAX, 1, 1)] {
        assert!(rectangular_mask(args.0, args.1, args.2).is_none());
    }
}

#[test]
fn invalid_rings_and_limits() {
    for bad in [
        &[][..],
        &[(0, 0), (1, 1), (0, 0)],
        &[(0, 0), (0, 0), (1, 1)],
        &[(1, 0), (2, 0), (0, 0)],
        &[(0, 0), (4, 4), (0, 4), (4, 0)],
    ] {
        let err = pack_polygons(
            1,
            &[PolygonItem::new((), L), PolygonItem::new((), bad)],
            NONE,
            ONCE,
        )
        .unwrap_err();
        assert_eq!(
            err,
            PackError::InvalidInput(InvalidInput::Contour { index: 1 })
        );
        assert_eq!(err.to_string(), "invalid input: invalid contour for item 1");
    }
    let huge = PolygonItem::new((), &[(i64::MIN, 0), (0, 0), (0, 1)]);
    assert_eq!(
        pack_polygons(1, &[huge], NONE, ONCE),
        Err(PackError::Overflow)
    );
    assert_eq!(
        pack_polygons(5, &[PolygonItem::new((), L)], NONE, ONCE),
        Err(PackError::Infeasible { index: 0 })
    );
    assert_eq!(
        pack_polygons::<()>(1, &[], NONE, ONCE)
            .unwrap()
            .strip_length,
        0
    );
    let straight = PolygonItem::new((), &[(0, 0), (1, 0), (2, 0), (2, 1), (0, 1)]);
    assert_eq!(
        pack_polygons(2, &[straight], NONE, ONCE)
            .unwrap()
            .density_ppm,
        1_000_000
    );
}

#[test]
fn timed_result_replays() {
    let items = [PolygonItem::new(0, L).with_may_turn(true); 10];
    for time in [Duration::ZERO, Duration::from_millis(5)] {
        let result =
            pack_polygons(15, &items, NONE, PackOptions::time(time).with_seed(17)).unwrap();
        assert_eq!(
            result,
            pack_polygons(
                15,
                &items,
                NONE,
                PackOptions::rounds(result.rounds_completed).with_seed(17)
            )
            .unwrap()
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    #[test]
    fn grid_occupancy(sizes in prop::collection::vec((2i64..8,2i64..8),1..8),gap in 0i64..3,seed in any::<u64>()){
        let rings:Vec<_>=sizes.iter().map(|&(w,h)|[(0,0),(w,0),(w,1),(1,1),(1,h),(0,h)]).collect();
        let items:Vec<_>=rings.iter().enumerate().map(|(i,r)|PolygonItem::new(i,r).with_may_turn(true)).collect();
        let boxes:Vec<_>=sizes.iter().enumerate().map(|(i,&(w,h))|Item::new(i,w,h).with_may_turn(true)).collect();
        let options=PackOptions::rounds(4).with_seed(seed);
        let c=Clearance{item:gap,edge:1,end:2};
        let result=pack_polygons(12,&items,c,options).unwrap();
        prop_assert!(result.strip_length<=pack_rectangles(12,&boxes,c,options).unwrap().strip_length);
        prop_assert_eq!(result.placements.len(),items.len());
        let mut cells=Vec::<Point>::new();
        for (i,p) in result.placements.iter().enumerate(){
            prop_assert_eq!(p.key,i);
            let (w,h)=sizes[i];
            let mut own=Vec::new();
            for (u,v) in (0..w).map(|x|(x,0)).chain((1..h).map(|y|(0,y))){
                let (x,y)=if p.turned {(p.x+h-1-v,p.y+u)}else{(p.x+u,p.y+v)};
                prop_assert!((1..11).contains(&x) && (2..result.strip_length-2).contains(&y));
                prop_assert!(cells.iter().all(|&(a,b)|(x-a).abs().max((y-b).abs())>gap));
                own.push((x,y));
            }
            cells.extend(own);
        }
    }
}

#[test]
fn check_external_layouts_in_original_units() {
    use stripnest::validate_polygon_layout;
    let c = Clearance {
        item: 1,
        edge: 2,
        end: 3,
    };
    let items = [
        PolygonItem::new(7, L),
        PolygonItem::new(7, &[(0, 0), (3, 0), (3, 3), (0, 3)]).with_may_turn(true),
    ];
    let check = |poses: &[(Point, bool)]| validate_polygon_layout(10, &items, c, poses).unwrap();
    let poses = [((2, 3), false), ((5, 6), true)];
    let valid = check(&poses).unwrap();
    assert_eq!((valid.strip_length, valid.density_ppm), (12, 241_667));
    assert!(check(&poses[..1]).is_none());
    for bad in [
        ((2, 3), true),
        ((1, 3), false),
        ((3, 3), false),
        ((2, 2), false),
    ] {
        assert!(check(&[bad, poses[1]]).is_none());
    }
    assert!(check(&[poses[0], ((4, 6), false)]).is_none());
    assert_eq!(
        validate_polygon_layout::<i32>(10, &[], c, &[])
            .unwrap()
            .unwrap()
            .density_ppm,
        0
    );
    assert_eq!(
        validate_polygon_layout(10, &items, c, &[poses[0], ((5, i64::MAX), true)]),
        Err(PackError::Overflow)
    );
}
