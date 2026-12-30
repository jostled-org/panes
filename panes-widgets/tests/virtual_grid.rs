use panes::Rect;
use panes_widgets::*;
use std::ops::Range;

fn layout(width: f32, height: f32) -> GridLayout {
    GridLayout {
        bounds: Rect {
            x: 3.,
            y: 7.,
            w: width,
            h: height,
        },
        row_height: 10.,
        column_width: 10.,
        row_header_width: 10.,
        column_header_height: 10.,
    }
}
fn cell(row: Key, column: Key) -> CellKey {
    CellKey { row, column }
}

fn paint(grid: &VirtualGrid, rows: Range<usize>, columns: Range<usize>, filled: usize) {
    let view = grid.view();
    assert_eq!(view.visible_rows(), rows);
    assert_eq!(view.visible_columns(), columns);
    let mut visited = Vec::new();
    let mut headers = 0;
    let frame = view.frame(99, "Sparse", |hit| match hit {
        GridHit::Cell(key) => {
            visited.push(key);
            ((key.row + 800) % 50_000 == key.column).then(|| GridLabel::new("X"))
        }
        _ => {
            headers += 1;
            Some(GridLabel::new("label"))
        }
    });
    let expected: Vec<_> = rows
        .clone()
        .flat_map(|r| columns.clone().map(move |c| cell(r as u64, c as u64)))
        .collect();
    assert_eq!(visited, expected);
    assert_eq!(headers, rows.len() + columns.len());
    assert_eq!(
        frame
            .tiles()
            .filter(|tile| tile.label.text.as_ref() == "X")
            .count(),
        filled
    );
}

#[test]
fn sparse_matrix_only_requests_visible_keys() {
    for count in [50_000, 100_000] {
        let keys: Vec<_> = (0..count).collect();
        let mut grid = VirtualGrid::new(&keys, &keys, layout(310., 210.)).unwrap();
        grid.scroll_to(100, 900);
        let selected = Some(cell(100, 929));
        grid.set_focus(selected).unwrap();
        grid.select(selected).unwrap();
        paint(&grid, 100..120, 900..930, 20);
        let next = cell(100, 930);
        assert_eq!(grid.navigate(Motion::Step(Direction::Right)), Some(next));
        paint(&grid, 100..120, 901..931, 19);
        grid.scroll_by(20, 0);
        paint(&grid, 120..140, 901..931, 11);
        assert_eq!(grid.activate(), None);
        grid.set_layout(layout(155., 210.)).unwrap();
        paint(&grid, 120..140, 901..916, 0);
        assert_eq!(grid.focused(), Some(next));
        grid.reveal(next).unwrap();
        paint(&grid, 100..120, 917..932, 3);
        assert_eq!(grid.activate(), Some(next));
        assert_eq!(grid.selected(), selected);
        assert_eq!(grid.navigate(Motion::PageDown), Some(cell(120, 930)));
        assert_eq!(grid.view().visible_rows(), 101..121);
    }
}

#[test]
fn refresh_is_atomic_and_reports_both_losses() {
    let keys = [0, 2, 3, u64::MAX];
    let mut grid = VirtualGrid::new(&keys, &keys, layout(30., 30.)).unwrap();
    let a = cell(0, 2);
    let b = cell(2, u64::MAX);
    grid.set_focus(Some(a)).unwrap();
    grid.select(Some(b)).unwrap();
    let reverse = [u64::MAX, 3, 2, 0];
    assert_eq!(
        grid.refresh(&reverse, &reverse).unwrap(),
        GridLoss::default()
    );
    assert_eq!(grid.activate(), Some(a));
    assert_eq!(grid.first_cell(), Some(cell(2, 2)));
    assert_eq!(
        grid.refresh(&keys, &[2, 2]),
        Err(VirtualGridError::DuplicateColumn(2))
    );
    assert_eq!(
        grid.refresh(&[0, 0], &keys),
        Err(VirtualGridError::DuplicateRow(0))
    );
    assert_eq!(
        grid.scroll_to_cell(cell(3, 77)),
        Err(VirtualGridError::MissingColumn(77))
    );
    assert_eq!(grid.first_cell(), Some(cell(2, 2)));
    let lost = grid.refresh(&[2, 3], &[2, 3]).unwrap();
    assert_eq!(lost.focus, Some((a, LostAxis::Row)));
    assert_eq!(lost.selection, Some((b, LostAxis::Column)));
    assert_eq!((grid.focused(), grid.selected()), (None, None));
    grid.set_focus(Some(cell(2, 2))).unwrap();
    grid.select(grid.focused()).unwrap();
    let both = grid.refresh(&[], &[]).unwrap();
    assert_eq!(both.focus, Some((cell(2, 2), LostAxis::Both)));
    assert_eq!(both.focus, both.selection);
    assert_eq!(grid.navigate(Motion::First), None);
    assert_eq!(grid.first_cell(), None);
}

#[test]
fn viewports_sync_by_key_and_clamp_independently() {
    let mut a = VirtualGrid::new(&[1, 2, 3], &[4, 5, 6], layout(20., 20.)).unwrap();
    let mut b = VirtualGrid::new(&[3, 2, 1], &[6, 4, 5], layout(30., 30.)).unwrap();
    a.scroll_by(isize::MAX, isize::MAX);
    a.select(Some(cell(1, 5))).unwrap();
    assert_eq!(b.selected(), None);
    b.scroll_to_cell(a.first_cell().unwrap()).unwrap();
    b.select(a.selected()).unwrap();
    assert_eq!(b.first_cell(), Some(cell(3, 6)));
    assert_eq!(a.first_cell(), b.first_cell());
    b.scroll_to(usize::MAX, usize::MAX);
    assert_eq!(b.first_cell(), Some(cell(2, 4)));
    assert_ne!(b.first_cell(), a.first_cell());
    a.scroll_by(isize::MIN, isize::MIN);
    assert_eq!(a.first_cell(), Some(cell(1, 4)));
    assert_eq!(
        b.select(Some(cell(9, 4))),
        Err(VirtualGridError::MissingRow(9))
    );
    assert_eq!(b.selected(), Some(cell(1, 5)));
}

#[test]
fn clipped_geometry_and_hits_share_edges() {
    let keys = [11, 12, 13, 14];
    let mut grid = VirtualGrid::new(&keys, &keys, layout(25., 26.)).unwrap();
    grid.scroll_to(1, 1);
    let view = grid.view();
    assert_eq!(
        view.body(),
        Rect {
            x: 13.,
            y: 17.,
            w: 15.,
            h: 16.
        }
    );
    assert_eq!(view.hit(3., 7.), None);
    assert_eq!(view.hit(13., 7.), Some(GridHit::ColumnHeader(12)));
    assert_eq!(view.hit(3., 17.), Some(GridHit::RowHeader(12)));
    assert_eq!(view.hit(13., 17.), Some(GridHit::Cell(cell(12, 12))));
    assert_eq!(view.hit(23., 27.), Some(GridHit::Cell(cell(13, 13))));
    assert_eq!(view.hit(28., 27.), None);
    assert_eq!(view.hit(23., 33.), None);
    assert_eq!(view.hit(f32::NAN, 7.), None);
    let last = view.cells().last().unwrap().bounds;
    assert_eq!((last.w, last.h), (5., 6.));
    for extent in [0.7, 3.125, 8.33, 25.] {
        grid.set_layout(GridLayout {
            row_height: extent,
            column_width: extent,
            ..layout(25., 26.)
        })
        .unwrap();
        let view = grid.view();
        for tile in view.items() {
            let (x, y) = tile.bounds.center();
            assert_eq!(view.hit(x, y), Some(tile.hit));
            assert_eq!(view.hit(tile.bounds.x, tile.bounds.y), Some(tile.hit));
        }
    }
}

#[test]
fn collapsed_axes_preserve_keys_and_reject_bad_geometry() {
    let mut grid = VirtualGrid::new(&[1, 2, 3], &[1, 2, 3], layout(0., 0.)).unwrap();
    grid.set_focus(Some(cell(3, 3))).unwrap();
    grid.reveal(cell(3, 3)).unwrap();
    assert_eq!(grid.navigate(Motion::Home), None);
    assert_eq!(grid.view().items().count(), 0);
    grid.set_layout(layout(8., 25.)).unwrap();
    assert_eq!(grid.view().cells().count(), 0);
    assert_eq!(grid.view().row_headers().count(), 1);
    assert_eq!(grid.activate(), None);
    grid.set_layout(layout(11., 11.)).unwrap();
    assert_eq!(grid.activate(), Some(cell(3, 3)));
    for value in [f32::NAN, f32::INFINITY, -1.] {
        assert!(grid.set_layout(layout(value, 10.)).is_err());
        assert!(
            grid.set_layout(GridLayout {
                row_header_width: value,
                ..layout(99., 99.)
            })
            .is_err()
        );
    }
    assert!(
        grid.set_layout(GridLayout {
            row_height: 0.,
            ..layout(99., 99.)
        })
        .is_err()
    );
    assert_eq!(grid.view().cells().count(), 1);
    assert!(grid.refresh(&[1, 2], &[]).unwrap().focus.is_some());
    assert_eq!(grid.view().row_headers().count(), 1);
    assert_eq!(grid.view().cells().count(), 0);
}

#[test]
fn motion_is_keyed_and_scroll_never_transfers_focus() {
    use Direction::*;
    use Motion::*;
    let keys = [1, 2, 3, 4, 5];
    let mut grid = VirtualGrid::new(&keys, &keys, layout(30., 30.)).unwrap();
    for (motion, row, col) in [
        (Step(Right), 1, 1),
        (Step(Down), 2, 1),
        (End, 2, 5),
        (Step(Left), 2, 4),
        (PageDown, 4, 4),
        (Step(Up), 3, 4),
        (PageUp, 1, 4),
        (Home, 1, 1),
        (Last, 5, 5),
        (First, 1, 1),
    ] {
        assert_eq!(grid.navigate(motion), Some(cell(row, col)));
    }
    grid.scroll_to(2, 2);
    assert_eq!(
        grid.refresh(&[2, 3, 4, 5, 1], &[2, 3, 4, 5, 1]).unwrap(),
        GridLoss::default()
    );
    assert_eq!(grid.first_cell(), Some(cell(3, 3)));
    assert_eq!(grid.activate(), None);
    assert_eq!(grid.navigate(Step(Up)), Some(cell(5, 1)));
    assert_eq!(grid.selected(), None);
}

#[test]
fn rounded_edges_determine_page_capacity() {
    let keys: Vec<Key> = (0..20).collect();
    let mut grid = VirtualGrid::new(
        &keys,
        &keys,
        GridLayout {
            bounds: Rect {
                x: 0.,
                y: 0.,
                w: 1.,
                h: 1.,
            },
            row_header_width: 0.,
            column_header_height: 0.,
            column_width: 0.1,
            row_height: 0.1,
        },
    )
    .unwrap();
    assert_eq!(grid.view().visible_columns(), 0..10);
    grid.scroll_to(usize::MAX, usize::MAX);
    assert_eq!(grid.view().visible_columns(), 10..20);
    assert_eq!(grid.view().visible_rows(), 10..20);
    assert_eq!(grid.view().row_headers().count(), 0);
    assert_eq!(grid.view().column_headers().count(), 0);
    grid.set_focus(Some(cell(19, 19))).unwrap();
    assert_eq!(grid.navigate(Motion::PageUp), Some(cell(9, 19)));
}
