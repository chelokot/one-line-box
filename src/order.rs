//! Tests that the line keeps to itself.
use crate::measure::orders;
use crate::style::PEN;

const VIEWS: usize = 3000;

#[test]
fn there_is_white_between_any_two_strands() {
    for (view, order) in orders(0, VIEWS).iter().enumerate() {
        assert!(order.crossings == 0 && order.gap > PEN, "view {view}: {order:?}");
    }
}
