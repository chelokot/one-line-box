//! Tests that the line keeps to itself and that it draws the box.
use crate::goal::fit;
use crate::measure::{on_all_processors, orders, random_view};
use crate::style::PEN;

const VIEWS: usize = 3000;
const LEAST_FIT: f64 = 0.75;

#[test]
fn there_is_white_between_any_two_strands() {
    for (view, order) in orders(0, VIEWS).iter().enumerate() {
        assert!(order.crossings == 0 && order.gap > PEN, "view {view}: {order:?}");
    }
}

#[test]
fn with_short_gaps_filled_it_is_the_figure() {
    for (view, fit) in on_all_processors(VIEWS, |view| fit(&random_view(view))).iter().enumerate() {
        assert!(fit.share > LEAST_FIT, "view {view}: {fit:?}");
    }
}
