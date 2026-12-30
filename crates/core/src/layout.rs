//! Where the islands go: side by side, the whole row in the middle of the screen.

use crate::{rect, Rect};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item<K> {
    pub kind: K,
    pub w: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed<K> {
    pub kind: K,
    pub x: f32,
    pub w: f32,
}

/// A row of islands, centred as a whole.
pub fn row<K: Copy>(items: &[Item<K>], width: f32, gap: f32) -> Vec<Placed<K>> {
    let total = items.iter().map(|i| i.w + gap).sum::<f32>() - gap;
    let mut x = ((width - total) / 2.0).round();
    let mut out = Vec::with_capacity(items.len());
    for i in items {
        out.push(Placed { kind: i.kind, x, w: i.w });
        x += i.w + gap;
    }
    out
}

/// What the place of an island is counted from. An island near an edge keeps its distance to it on every
/// screen, and whichever way it grows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Anchor {
    #[default]
    Middle,
    Left,
    Right,
}
/// Where the user has put an island.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub from: Anchor,
    pub off: f32,
}
impl Place {
    pub fn of(x: f32, w: f32, width: f32, margin: f32) -> Place {
        let middle = x + w / 2.0;
        if middle < width / 3.0 {
            Place { from: Anchor::Left, off: x - margin }
        } else if middle > width * 2.0 / 3.0 {
            Place { from: Anchor::Right, off: width - margin - x - w }
        } else {
            Place { from: Anchor::Middle, off: middle - width / 2.0 }
        }
    }
    /// The left edge of an island that is `w` wide.
    pub fn x(self, w: f32, width: f32, margin: f32) -> f32 {
        match self.from {
            Anchor::Left => margin + self.off,
            Anchor::Right => width - margin - self.off - w,
            Anchor::Middle => width / 2.0 + self.off - w / 2.0,
        }
    }
}

/// An island and the place it would like to have, if any.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Want<K> {
    pub kind: K,
    pub w: f32,
    pub x: Option<f32>,
    /// How firmly it stays there when it is in the way of others.
    pub weight: f32,
}

/// Islands where the user wants them. Those that would overlap move apart, as little as possible, and those without
/// a place go to the gap closest to the middle. From left to right.
pub fn scatter<K: Copy>(wants: &[Want<K>], width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let mut set: Vec<(Placed<K>, f32)> = wants.iter().filter_map(|i| Some((Placed { kind: i.kind, x: i.x?, w: i.w }, i.weight))).collect();
    for i in wants.iter().filter(|i| i.x.is_none()) {
        let mid = (width - i.w) / 2.0;
        let (mut from, mut best) = (margin, None::<f32>);
        let taken = apart(&set, width, gap, margin).into_iter().map(|p| (p.x, p.x + p.w + gap));
        for (start, next) in taken.chain([(width - margin + gap, 0.0)]) {
            let last = start - gap - i.w;
            if last >= from {
                let x = mid.clamp(from, last);
                if best.is_none_or(|b| (x - mid).abs() < (b - mid).abs()) {
                    best = Some(x);
                }
            }
            from = from.max(next);
        }
        set.push((Placed { kind: i.kind, x: best.unwrap_or(width - margin - i.w), w: i.w }, i.weight));
    }
    apart(&set, width, gap, margin)
}
fn apart<K: Copy>(set: &[(Placed<K>, f32)], width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let mut v = set.to_vec();
    v.sort_by(|a, b| (a.0.x + a.0.w / 2.0).total_cmp(&(b.0.x + b.0.w / 2.0)));
    // Without the widths of those before it, "not overlapping" is "not to the left of the one before". Neighbours
    // that break this share the mean of their places, by weight.
    let mut blocks: Vec<(f32, f32, usize)> = vec![];
    let mut before = 0.0;
    for (p, weight) in &v {
        let mut b = (p.x - before, *weight, 1);
        while let Some(last) = blocks.pop_if(|l| l.0 > b.0) {
            let sum = last.1 + b.1;
            b = ((last.0 * last.1 + b.0 * b.1) / sum, sum, last.2 + b.2);
        }
        blocks.push(b);
        before += p.w + gap;
    }
    let last = (width - margin - (before - gap)).floor().max(margin);
    let mut before = 0.0;
    let shifts = blocks.iter().flat_map(|b| std::iter::repeat_n(b.0.clamp(margin, last).round(), b.2));
    v.iter()
        .zip(shifts)
        .map(|((p, _), x)| {
            let out = Placed { x: x + before, ..*p };
            before += p.w + gap;
            out
        })
        .collect()
}

/// One island of a row takes a different width and the others make room for it. `hold` says which
/// point of it stays where it was: 0 is the left edge, 1 the right one. Who no longer fits is left out.
/// `loose`: there may be gaps in the row, and who is not in the way stays.
#[allow(clippy::too_many_arguments)]
pub fn grow<K: Copy + PartialEq>(row: &[Placed<K>], who: K, w: f32, hold: f32, width: f32, gap: f32, margin: f32, loose: bool) -> Vec<Placed<K>> {
    let Some(at) = row.iter().position(|p| p.kind == who) else { return row.to_vec() };
    let (old, last) = (row[at], (width - margin - w).max(margin));
    let new = Placed { x: (old.x + (old.w - w) * hold).round().clamp(margin, last), w, ..old };
    let mut out = vec![new];
    let mut x = new.x;
    for p in row[..at].iter().rev() {
        x -= gap + p.w;
        if loose {
            x = x.min(p.x);
        }
        if x < margin {
            break;
        }
        out.insert(0, Placed { x, ..*p });
    }
    let mut x = new.x + new.w + gap;
    for p in &row[at + 1..] {
        if loose {
            x = x.max(p.x);
        }
        if x + p.w > width - margin {
            break;
        }
        out.push(Placed { x, ..*p });
        x += p.w + gap;
    }
    out
}

/// How many apps fit. With overflow one slot goes to the "more" button.
pub fn fit_apps(count: usize, slot: f32, pad: f32, room: f32) -> usize {
    let slots = ((room - pad) / slot).floor().max(1.0) as usize;
    if count <= slots {
        count
    } else {
        slots.saturating_sub(1)
    }
}

/// Where a dragged thing belongs, given the centres of all things in order (its own included).
/// A neighbour gives way only once the pointer passes its centre.
pub fn drop_index(centres: &[f32], from: usize, x: f32) -> usize {
    let mut i = from;
    while i + 1 < centres.len() && x > centres[i + 1] {
        i += 1;
    }
    while i > 0 && x < centres[i - 1] {
        i -= 1;
    }
    i
}

pub fn move_item<T>(v: &mut Vec<T>, from: usize, to: usize) {
    if from != to && from < v.len() && to < v.len() {
        let x = v.remove(from);
        v.insert(to, x);
    }
}

/// Where a window of that size goes when it is dropped at a point: around it, but never over the
/// edges of `work`, and no larger than that.
pub fn land(size: (f32, f32), at: (f32, f32), work: Rect) -> Rect {
    let (w, h) = (size.0.min(work.w), size.1.min(work.h));
    let within = |v: f32, a: f32, b: f32| v.clamp(a, b.max(a)).round();
    rect(within(at.0 - w / 2.0, work.x, work.right() - w), within(at.1 - h / 2.0, work.y, work.bottom() - h), w, h)
}

/// Tight bounding box `(x, y, w, h)` covering `boxes`, clamped to `0..w` and `0..h`.
/// Empty input yields `(0, 0, 1, 1)` so an input window stays tiny and never spans the screen.
pub fn input_bounds(boxes: &[(i32, i32, i32, i32, i32)], w: i32, h: i32) -> (i32, i32, i32, i32) {
    let (mw, mh) = (w.max(0), h.max(0));
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for &(l, t, r, b, _) in boxes {
        let (l, t, r, b) = (l.clamp(0, mw), t.clamp(0, mh), r.clamp(0, mw), b.clamp(0, mh));
        if r > l && b > t {
            min_x = min_x.min(l);
            min_y = min_y.min(t);
            max_x = max_x.max(r);
            max_y = max_y.max(b);
        }
    }
    if min_x < max_x && min_y < max_y {
        (min_x, min_y, max_x - min_x, max_y - min_y)
    } else {
        (0, 0, 1, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_dropped_window_stays_on_its_screen() {
        let work = rect(-1920.0, 360.0, 1920.0, 1040.0);
        assert_eq!(land((800.0, 600.0), (-960.0, 880.0), work), rect(-1360.0, 580.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1919.0, 361.0), work), rect(-1920.0, 360.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1.0, 1399.0), work), rect(-800.0, 800.0, 800.0, 600.0));
        assert_eq!(land((2560.0, 1400.0), (-5.0, 900.0), work), work);
    }
    fn it(k: char, w: f32) -> Item<char> {
        Item { kind: k, w }
    }
    fn even(p: &[Placed<char>]) -> bool {
        p.windows(2).all(|w| (w[1].x - w[0].x - w[0].w - 8.0).abs() < 1e-3)
    }
    #[test]
    fn the_row_is_centred_whatever_is_in_it() {
        for items in [vec![it('p', 230.0)], vec![it('s', 232.0), it('p', 230.0), it('a', 346.0), it('i', 96.0)], vec![it('p', 200.0), it('a', 300.0)]] {
            let p = row(&items, 1920.0, 8.0);
            let last = p.last().unwrap();
            assert!(even(&p) && p.len() == items.len(), "{p:?}");
            assert!((p[0].x - (1920.0 - last.x - last.w)).abs() <= 1.0, "{p:?}");
        }
    }
    #[test]
    fn neighbours_step_back_from_the_one_that_grows() {
        let r = row(&[it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1200.0, 8.0);
        let p = grow(&r, 'p', 400.0, 0.5, 1200.0, 8.0, 8.0, false);
        assert!(even(&p) && p.len() == 3);
        assert_eq!(p[1].x + 200.0, r[1].x + 100.0, "it stays over the same place");
        // The one at the end grows outwards and nobody has to move.
        let p = grow(&r, 's', 300.0, 1.0, 1200.0, 8.0, 8.0, false);
        assert_eq!((p[0].x + p[0].w, p[1], p[2]), (r[0].x + r[0].w, r[1], r[2]));
    }
    #[test]
    fn what_grows_stays_on_the_screen() {
        let r = row(&[it('w', 100.0), it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1000.0, 8.0);
        let p = grow(&r, 's', 400.0, 1.0, 1000.0, 8.0, 8.0, false);
        assert_eq!(p[0], Placed { kind: 's', x: 8.0, w: 400.0 });
        assert!(even(&p) && p.last().unwrap().x + p.last().unwrap().w <= 992.0);
        assert_eq!(p.iter().map(|p| p.kind).collect::<String>(), "spa", "the outermost gives way");
    }
    fn want(kind: char, w: f32, x: f32) -> Want<char> {
        Want { kind, w, x: Some(x), weight: 1.0 }
    }
    fn at(p: &[Placed<char>]) -> Vec<(char, f32)> {
        p.iter().map(|p| (p.kind, p.x)).collect()
    }
    #[test]
    fn islands_stay_where_they_were_put() {
        let v = [want('b', 100.0, 700.0), want('a', 200.0, 8.0), want('c', 50.0, 1142.0)];
        assert_eq!(at(&scatter(&v, 1200.0, 8.0, 8.0)), [('a', 8.0), ('b', 700.0), ('c', 1142.0)]);
        assert!(scatter::<char>(&[], 1200.0, 8.0, 8.0).is_empty());
    }
    #[test]
    fn islands_in_the_way_move_apart() {
        let mut v = [want('a', 100.0, 300.0), want('b', 100.0, 350.0), want('c', 100.0, 800.0)];
        assert_eq!(at(&scatter(&v, 1200.0, 8.0, 8.0)), [('a', 271.0), ('b', 379.0), ('c', 800.0)]);
        // The one that is held does not give way.
        v[1].weight = 1e6;
        assert_eq!(at(&scatter(&v, 1200.0, 8.0, 8.0)), [('a', 242.0), ('b', 350.0), ('c', 800.0)]);
        // On a narrow screen all of them still fit, in the same order.
        assert_eq!(at(&scatter(&v, 332.0, 8.0, 8.0)), [('a', 8.0), ('b', 116.0), ('c', 224.0)]);
    }
    #[test]
    fn a_new_island_takes_the_gap_closest_to_the_middle() {
        let new = Want { kind: 'n', w: 100.0, x: None, weight: 1.0 };
        assert_eq!(at(&scatter(&[want('a', 200.0, 480.0), new, want('z', 100.0, 850.0)], 1200.0, 8.0, 8.0)), [('a', 480.0), ('n', 688.0), ('z', 850.0)]);
        // Without one, the others make room.
        let p = scatter(&[want('a', 150.0, 60.0), new, want('b', 100.0, 270.0)], 400.0, 8.0, 8.0);
        assert!(even(&p) && p.len() == 3 && p[0].x >= 8.0 && p[2].x + p[2].w <= 392.0, "{p:?}");
    }
    #[test]
    fn a_place_is_kept_on_other_screens() {
        for (x, from) in [(20.0, Anchor::Left), (900.0, Anchor::Middle), (1700.0, Anchor::Right)] {
            let p = Place::of(x, 120.0, 1920.0, 8.0);
            assert_eq!((p.from, p.x(120.0, 1920.0, 8.0)), (from, x));
        }
        // It keeps its distance to the edge, and to the middle.
        assert_eq!(Place::of(1700.0, 212.0, 1920.0, 8.0).x(300.0, 2560.0, 8.0), 2560.0 - 8.0 - 300.0);
        assert_eq!(Place::of(910.0, 100.0, 1920.0, 8.0).x(200.0, 2560.0, 8.0), 1180.0);
    }
    #[test]
    fn who_is_not_in_the_way_of_a_panel_stays() {
        let r = [Placed { kind: 'a', x: 8.0, w: 100.0 }, Placed { kind: 'p', x: 500.0, w: 200.0 }, Placed { kind: 'b', x: 720.0, w: 100.0 }];
        assert_eq!(at(&grow(&r, 'p', 400.0, 0.5, 1200.0, 8.0, 8.0, true)), [('a', 8.0), ('p', 400.0), ('b', 808.0)]);
    }
    #[test]
    fn overflow_keeps_room_for_more() {
        assert_eq!(fit_apps(5, 40.0, 10.0, 210.0), 5);
        assert_eq!(fit_apps(6, 40.0, 10.0, 210.0), 4);
        assert_eq!(fit_apps(3, 40.0, 10.0, 0.0), 0);
    }
    #[test]
    fn neighbours_wait_for_the_pointer() {
        let c = [20.0, 60.0, 100.0, 140.0];
        assert_eq!(drop_index(&c, 1, 95.0), 1);
        assert_eq!(drop_index(&c, 1, 101.0), 2);
        assert_eq!(drop_index(&c, 1, 500.0), 3);
        assert_eq!(drop_index(&c, 3, 19.0), 0);
        let mut v = vec![1, 2, 3, 4];
        move_item(&mut v, 0, 2);
        assert_eq!(v, [2, 3, 1, 4]);
    }
    #[test]
    fn input_bounds_tightly_wraps_active_regions() {
        assert_eq!(input_bounds(&[], 1920, 1080), (0, 0, 1, 1));
        assert_eq!(input_bounds(&[(500, 500, 500, 520, 0), (-50, -50, -10, -10, 0)], 1920, 1080), (0, 0, 1, 1));
        let bar_and_panel = [(400, 1020, 1520, 1080, 20), (760, 420, 1160, 1020, 24)];
        let b = input_bounds(&bar_and_panel, 1920, 1080);
        assert_eq!(b, (400, 420, 1120, 660));
        assert!(b.2 < 1920 && b.3 < 1080);
        assert_eq!(input_bounds(&[(-40, 1030, 2000, 1120, 18)], 1920, 1080), (0, 1030, 1920, 50));
    }
}
