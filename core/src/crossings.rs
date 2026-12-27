//! Tests that the line never crosses itself.
use crate::hand::Dot;
use crate::measure::{on_all_processors, random, random_view};
use crate::near::piece;
use crate::outline::outline;
use crate::untie::*;

/// Looks at every pair of pieces, so that it does not trust the search for neighbours.
fn crosses_itself(line: &[Dot]) -> bool {
    let pieces: Vec<[Dot; 2]> = (0..line.len()).map(|n| piece(line, n)).collect();
    pieces.iter().enumerate().any(|(n, one)| pieces[n + 1..].iter().any(|two| crosses(*one, *two)))
}

/// Whatever the line is, it comes out through the same dots and without a crossing.
#[test]
fn any_scribble_comes_out_without_a_crossing() {
    let scribble = |seed: usize| -> Vec<Dot> { (0..10 + seed % 150).map(|n| random(seed * 1000 + n)).map(|[x, y, ink, _]| [x * 90.0, y * 60.0, ink]).collect() };
    let is_right = |seed: usize| {
        let [mut before, mut after] = [scribble(seed), untied(scribble(seed))];
        let is_untied = !crosses_itself(&after);
        [&mut before, &mut after].into_iter().for_each(|line| line.sort_by(|one, two| one.partial_cmp(two).unwrap()));
        is_untied && before == after
    };
    assert!(on_all_processors(300, is_right).into_iter().all(|is_right| is_right));
}

#[test]
fn no_box_crosses_itself() {
    let count = std::env::var("COUNT").map_or(1000, |count| count.parse().unwrap());
    assert!(on_all_processors(count, |seed| crossing(&outline(&random_view(seed)), 0.0, |_, _| ())).into_iter().all(|crossing| crossing.is_none()));
    assert!(on_all_processors(16, |seed| crosses_itself(&outline(&random_view(seed)))).into_iter().all(|crosses| !crosses));
}
