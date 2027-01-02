use std::time::Duration;
use stripnest::{
    Clearance, PackOptions,
    print::{Artwork, Sheet, render_with},
};
use stripnest_sparrow::{Start, pack};

#[test]
fn one_plan_for_both_outputs() {
    let pixels = [[97, 27, 0, 1]; 400];
    let art = Artwork {
        key: "design",
        width: 20,
        pixels: &pixels,
        margin: 2,
        may_turn: false,
    };
    let sheet = Sheet {
        width: 64,
        pixels_per_meter: 11811,
        clearance: Clearance {
            item: 4,
            edge: 2,
            end: 2,
        },
        register: 2,
        cut_mask: true,
    };
    let files = render_with(
        &sheet,
        &[
            art,
            Artwork {
                key: "copy",
                width: 20,
                pixels: &pixels,
                margin: 2,
                may_turn: true,
            },
        ],
        |w, items, c| {
            let result = pack(
                w,
                items,
                c,
                PackOptions::rounds(1),
                Start::Warm,
                9,
                Duration::from_millis(10),
            )?;
            assert_eq!(result.start, Some(Start::Warm));
            Ok(result.packing)
        },
    )
    .unwrap();
    assert_eq!(files.packing.strip_length, 40);
    assert_eq!(files.cut_svg.unwrap().matches("<path ").count(), 2);
    assert!(files.print_png.starts_with(b"\x89PNG"));
}
