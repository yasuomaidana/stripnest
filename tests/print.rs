#![cfg(feature = "print")]
use std::io::Cursor;
use stripnest::{
    Clearance, PackOptions,
    print::{Artwork, Sheet, render},
};

const CLEAR: [u8; 4] = [0; 4];
const INK: [u8; 4] = [10, 110, 250, 255];
const FAINT: [u8; 4] = [233, 12, 96, 1];

fn sheet(width: u32) -> Sheet {
    Sheet {
        width,
        pixels_per_meter: 10000,
        clearance: Clearance::default(),
        register: 0,
        cut_mask: false,
    }
}

fn art(width: u32, pixels: &[[u8; 4]]) -> Artwork<'_, ()> {
    Artwork {
        key: (),
        width,
        pixels,
        margin: 0,
        may_turn: false,
    }
}

fn decode(bytes: &[u8]) -> Vec<[u8; 4]> {
    let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
    let dims = reader.info().pixel_dims.unwrap();
    assert_eq!(
        (dims.xppu, dims.yppu, dims.unit),
        (10000, 10000, png::Unit::Meter)
    );
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    buf[..info.buffer_size()].as_chunks::<4>().0.to_vec()
}

#[test]
fn interlock_and_export_independent_files() {
    let mut stock = sheet(3);
    let pixels = [INK, CLEAR, CLEAR, INK, CLEAR, CLEAR, INK, INK, INK];
    let images = [art(3, &pixels), art(2, &[FAINT; 4])];
    let plain = render(&stock, &images, PackOptions::rounds(2)).unwrap();
    assert!(plain.cut_svg.is_none());
    assert_eq!(plain.ink_density_ppm, 1_000_000);
    assert_eq!(
        decode(&plain.print_png),
        [INK, FAINT, FAINT, INK, FAINT, FAINT, INK, INK, INK]
    );
    stock.cut_mask = true;
    let cut = render(&stock, &images, PackOptions::rounds(2)).unwrap();
    assert_eq!(plain.print_png, cut.print_png);
    let svg = cut.cut_svg.unwrap();
    assert!(svg.contains(r#"width="0.300000mm" height="0.300000mm" viewBox="0 0 3 3""#));
    assert_eq!(svg.matches("<path ").count(), 2);
    assert!(svg.contains("M3,2 3,0 1,0 1,2 Z"));
}

#[test]
fn turned_pixels_marks_and_knife_reserve() {
    let mut stock = sheet(5);
    stock.register = 1;
    stock.cut_mask = true;
    let half = [122, 200, 1, 128];
    let pixels = [CLEAR, INK, FAINT, half, INK, CLEAR];
    let mut picture = art(6, &pixels);
    picture.margin = 1;
    picture.may_turn = true;
    let result = render(&stock, &[picture], PackOptions::rounds(1)).unwrap();
    assert!(result.packing.placements[0].turned);
    assert_eq!(result.packing.strip_length, 12);
    assert_eq!(
        (result.packing.density_ppm, result.ink_density_ppm),
        (300_000, 66_667)
    );
    let mut expected = vec![CLEAR; 60];
    for i in [6, 8, 51, 53] {
        expected[i] = [0, 0, 0, 255]
    }
    for (i, color) in [INK, half, FAINT, INK].into_iter().enumerate() {
        expected[(4 + i) * 5 + 1] = color
    }
    assert_eq!(decode(&result.print_png), expected);
    assert!(result.cut_svg.unwrap().contains("M3,3 0,3 0,9 3,9 Z"));
}

#[test]
fn disconnected_and_faint_pixels_survive() {
    let mut pixels = [CLEAR; 60];
    for i in [0, 8, 57, 59] {
        pixels[i] = FAINT
    }
    let result = render(&sheet(3), &[art(3, &pixels)], PackOptions::rounds(1)).unwrap();
    assert_eq!(decode(&result.print_png), pixels);
    assert!(result.ink_density_ppm < result.packing.density_ppm);
}

#[test]
fn malformed_jobs() {
    for img in [
        art(0, &[INK]),
        art(2, &[INK]),
        art(1, &[CLEAR]),
        art(1, &[]),
    ] {
        assert!(render(&sheet(2), &[img], PackOptions::rounds(1)).is_err())
    }
    let mut stock = sheet(3);
    stock.register = 1;
    assert!(render(&stock, &[art(1, &[INK])], PackOptions::rounds(1)).is_err());
}

#[test]
fn replay_saved_layout_and_reject_invalid_poses() {
    use stripnest::print::render_with;
    let mut stock = sheet(8);
    stock.register = 1;
    stock.cut_mask = true;
    let images = [art(2, &[INK; 4]), art(2, &[FAINT; 4])];
    let original = render(&stock, &images, PackOptions::rounds(1)).unwrap();
    let saved = original.packing;
    let replay = render_with(&stock, &images, |_, _, _| Ok(saved.clone())).unwrap();
    assert_eq!(replay.print_png, original.print_png);
    assert_eq!(replay.cut_svg, original.cut_svg);
    assert!(
        render_with(&stock, &images, |_, _, _| {
            let mut stale = saved;
            stale.placements[0].y = 0;
            Ok(stale)
        })
        .is_err()
    );
}
