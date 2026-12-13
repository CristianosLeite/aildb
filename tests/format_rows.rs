//! Rows that are in several runs of bytes.

use aildb::format::rows::Rows;

#[test]
fn the_rows_of_runs_follow_each_other() {
    let a = [1u8, 2, 3, 4, 5, 6];
    let b: [u8; 0] = [];
    let c = [7u8, 8, 9];
    let d = [10u8, 11, 12, 13, 14, 15, 16, 17, 18];
    let rows = Rows::new(3, &[&a, &b, &c, &d]);
    assert_eq!((rows.len(), rows.width(), rows.is_empty()), (6, 3, false));
    let all: Vec<&[u8]> = (0..rows.len()).map(|i| rows.row(i)).collect();
    assert_eq!(
        all,
        [
            &[1u8, 2, 3][..],
            &[4, 5, 6],
            &[7, 8, 9],
            &[10, 11, 12],
            &[13, 14, 15],
            &[16, 17, 18]
        ]
    );
}

#[test]
fn what_is_after_the_last_whole_row_of_a_run_is_no_row() {
    let a = [1u8, 2, 3, 4, 5];
    let b = [6u8, 7];
    let rows = Rows::new(2, &[&a, &b]);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows.row(1), [3, 4]);
    assert_eq!(rows.row(2), [6, 7]);
    assert!(Rows::whole(4, &[1, 2, 3]).is_empty());
    assert!(Rows::new(4, &[]).is_empty());
}
