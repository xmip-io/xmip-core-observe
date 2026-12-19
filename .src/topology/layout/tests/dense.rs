use super::*;

#[test]
fn varied_external_counts_remain_distinct_and_use_width_when_dense() {
    let of = cluster(&str::to_string, false);
    for count in [1, 3, 7, 9, 15, 20, 37, 64] {
        let topology = drawn(&of, count);
        let places = layout(&topology, "cluster", &[]);
        for column in [Column::TxParty, Column::RxParty] {
            let side: Vec<_> = places
                .iter()
                .filter(|place| place.column == column)
                .collect();
            assert_eq!(side.len(), count);
            assert!(side.iter().all(|one| (0.0..=1.0).contains(&one.y)));
            for one in &side {
                for other in side.iter().filter(|other| other.id != one.id) {
                    assert!((one.x - other.x).abs() > 0.08 || (one.y - other.y).abs() > 0.0001);
                }
            }
            assert!(
                side.iter()
                    .filter(|one| (one.x - side[0].x).abs() < f64::EPSILON)
                    .count()
                    <= count.div_ceil(3).max(8)
            );
        }
    }
}
