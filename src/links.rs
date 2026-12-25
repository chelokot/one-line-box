use crate::vector::Point;

#[derive(Clone, Copy)]
pub enum More {
    Nothing,
    Bridge { from: Point, to: Point, cap: f64 },
    Lids(usize, usize),
}

#[derive(Clone, Copy)]
pub struct Link {
    pub a: usize,
    pub b: usize,
    pub weight: f64,
    pub slack: f64,
    pub more: More,
}

pub fn settle(links: &mut [Link], nodes: usize) {
    let mut group: Vec<usize> = (0..nodes).collect();
    let mut order: Vec<usize> = (0..links.len()).collect();
    order.sort_by(|&p, &q| links[q].weight.total_cmp(&links[p].weight));
    let mut around: Vec<Vec<usize>> = vec![Vec::new(); nodes];
    let mut spare = Vec::new();
    for at in order {
        let Link { a, b, .. } = links[at];
        let (kept, merged) = (group[b], group[a]);
        if kept == merged {
            spare.push(at);
            continue;
        }
        group.iter_mut().filter(|g| **g == merged).for_each(|g| *g = kept);
        around[a].push(at);
        around[b].push(at);
        links[at].slack = f64::INFINITY;
    }
    for at in spare {
        let Link { a, b, weight, .. } = links[at];
        let mut path = Vec::new();
        walk(links, &around, a, b, usize::MAX, &mut path);
        links[at].slack = path.iter().map(|&used| weight - links[used].weight).fold(f64::MIN, f64::max);
        for used in path {
            links[used].slack = links[used].slack.min(links[used].weight - weight);
        }
    }
}

fn walk(links: &[Link], around: &[Vec<usize>], from: usize, to: usize, came: usize, path: &mut Vec<usize>) -> bool {
    if from == to {
        return true;
    }
    for &at in &around[from] {
        if at == came {
            continue;
        }
        path.push(at);
        if walk(links, around, links[at].a + links[at].b - from, to, at, path) {
            return true;
        }
        path.pop();
    }
    false
}
