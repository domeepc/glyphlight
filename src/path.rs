//! Ways over a grid of cells: A* and then straightening. The same input gives the same path on every system: the costs
//! are integers, the heap's key orders every tie, no hash map is walked, and the only floats in the choice are `+ * /`
//! and `sqrt`, which are exact.
//!
//! Cell (x, y) covers `x * size` to `(x + 1) * size`, likewise y; negatives work. A path's ground may rise and fall by
//! at most the search's `step` from a cell to the next, so small and large creatures share one grid.

use glam::{IVec2, Vec2, Vec3, ivec2};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::hash::{BuildHasherDefault, Hasher};

/// The ground of one cell.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cell {
    pub height: f32,
    /// 0: not walkable. 1: the cheapest ground. 9: nine times as dear.
    pub cost: u8,
}

/// What `Grid::find` gives.
#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    /// Middles of cells at the cells' heights, the start's cell first and the goal's last. Between two of them only
    /// passable cells are crossed, but the ground there may rise and fall in steps: z is right at the points only.
    Found(Vec<Vec3>),
    /// There is none: proof.
    NoWay,
    /// The limit was reached: there may still be one.
    GaveUp,
}

/// The length of a step, straight and diagonal. 99 / 70 is just above the root of 2, so a straight line is never dearer
/// than the steps it replaces, and the guess is never too high.
const STRAIGHT: u64 = 70;
const DIAGONAL: u64 = 99;
const BITS: i32 = 5;
const SIDE: i32 = 1 << BITS;

/// Squares of 32 by 32, made on demand. Never walked, as a hash map's order differs from run to run.
struct Pages<T>(HashMap<IVec2, Box<[T]>, BuildHasherDefault<Quick>>);

/// The usual hash is made to withstand whoever picks the keys; this one is read for every cell looked at.
#[derive(Default)]
struct Quick(u64);

impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|&b| self.write_i32(b.into()));
    }

    fn write_i32(&mut self, n: i32) {
        self.0 = (self.0.rotate_left(5) ^ n as u32 as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn finish(&self) -> u64 {
        // The map picks its place by the lowest bits, which a product mixes least.
        self.0 ^ self.0 >> 32
    }
}

fn split(at: IVec2) -> (IVec2, usize) {
    let inside = at & (SIDE - 1);
    (at >> BITS, (inside.y << BITS | inside.x) as usize)
}

impl<T: Copy + Default> Pages<T> {
    fn get(&self, at: IVec2) -> T {
        let (page, i) = split(at);
        self.0.get(&page).map_or_else(T::default, |p| p[i])
    }

    fn at(&mut self, at: IVec2) -> &mut T {
        let (page, i) = split(at);
        &mut self.0.entry(page).or_insert_with(|| vec![T::default(); (SIDE * SIDE) as usize].into())[i]
    }
}

#[derive(Clone, Copy, Default)]
struct Node {
    /// From the start, plus 1: 0 is not seen.
    spent: u64,
    from: IVec2,
}

/// The ground a game has told of. Cells must be within -2^30 to 2^30.
pub struct Grid {
    size: f32,
    cells: Pages<Cell>,
}

impl Grid {
    /// `size` is the side of a cell in world units, above 0. All cells start not walkable.
    pub fn new(size: f32) -> Self {
        Self { size, cells: Pages(HashMap::default()) }
    }

    /// Writes rows of `width` cells along x, then up y, from the cell `corner`: one cell or a loaded chunk. A last row
    /// that is not whole is left out. To unload, set `Cell::default()`: memory with nothing walkable is freed.
    pub fn set(&mut self, corner: IVec2, width: usize, cells: &[Cell]) {
        if width == 0 || cells.len() < width {
            return;
        }
        for (y, row) in cells.chunks_exact(width).enumerate() {
            for (x, &cell) in row.iter().enumerate() {
                *self.cells.at(corner + ivec2(x as i32, y as i32)) = cell;
            }
        }
        let far = corner + ivec2(width as i32 - 1, (cells.len() / width) as i32 - 1);
        let (low, high) = (split(corner).0, split(far).0);
        for y in low.y..=high.y {
            for x in low.x..=high.x {
                let page = ivec2(x, y);
                if self.cells.0.get(&page).is_some_and(|p| p.iter().all(|c| c.cost == 0)) {
                    self.cells.0.remove(&page);
                }
            }
        }
    }

    /// The cheapest way from the cell under `from` to the one under `to`, climbing or dropping at most `step` from a
    /// cell to the next (compared exactly: ask for a little more than the stairs' height). A diagonal needs both corner
    /// cells too, so no wall, cliff or pit is cut. `limit` is the most cells searched, but for the start's own cell,
    /// which is found even with 0. Keeps nothing between calls, so several threads may search at once.
    pub fn find(&self, from: Vec2, to: Vec2, step: f32, limit: usize) -> Route {
        let cell = |p: Vec2| (p / self.size).floor().as_ivec2();
        let way = match self.search(cell(from), cell(to), step, limit) {
            Ok(way) => way,
            Err(none) => return none,
        };
        let point = |at: IVec2| ((at.as_vec2() + 0.5) * self.size).extend(self.cells.get(at).height);
        Route::Found(self.straighten(&way, step).into_iter().map(point).collect())
    }

    /// Whether one may go from a cell to itself or one of the eight round it.
    fn passable(&self, a: IVec2, b: IVec2, step: f32) -> bool {
        let joined = |a: Cell, b: Cell| a.cost > 0 && b.cost > 0 && (a.height - b.height).abs() <= step;
        let (here, there) = (self.cells.get(a), self.cells.get(b));
        let round = |corner| {
            let c = self.cells.get(corner);
            joined(here, c) && joined(c, there)
        };
        joined(here, there) && (a.x == b.x || a.y == b.y || round(ivec2(a.x, b.y)) && round(ivec2(b.x, a.y)))
    }

    /// The cells from start to goal, and what was spent up to each, plus 1.
    fn search(&self, start: IVec2, goal: IVec2, step: f32, limit: usize) -> Result<Vec<(IVec2, u64)>, Route> {
        if self.cells.get(start).cost == 0 || self.cells.get(goal).cost == 0 {
            return Err(Route::NoWay);
        }
        // Eight ways over the cheapest ground.
        let guess = |at: IVec2| {
            let d = (goal - at).abs();
            2 * (DIAGONAL * d.min_element() as u64 + STRAIGHT * (d.max_element() - d.min_element()) as u64)
        };
        let mut nodes: Pages<Node> = Pages(HashMap::default());
        nodes.at(start).spent = 1;
        // Least total first, then the nearer to the goal; y and x settle what is left.
        let mut open = BinaryHeap::from([Reverse((1 + guess(start), guess(start), start.y, start.x))]);
        let mut left = limit;
        while let Some(Reverse((total, ahead, y, x))) = open.pop() {
            let at = ivec2(x, y);
            let spent = nodes.get(at).spent;
            if total - ahead != spent {
                continue; // a shorter way here was found since
            }
            if at == goal {
                let mut way = vec![(at, spent)];
                let mut at = at;
                while at != start {
                    at = nodes.get(at).from;
                    way.push((at, nodes.get(at).spent));
                }
                way.reverse();
                return Ok(way);
            }
            if left == 0 {
                return Err(Route::GaveUp);
            }
            left -= 1;
            let cost = self.cells.get(at).cost as u64;
            for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                let next = at + ivec2(dx, dy);
                if !self.passable(at, next, step) {
                    continue;
                }
                let length = if dx == 0 || dy == 0 { STRAIGHT } else { DIAGONAL };
                let new = spent + length * (cost + self.cells.get(next).cost as u64);
                let node = nodes.at(next);
                if node.spent == 0 || new < node.spent {
                    *node = Node { spent: new, from: at };
                    let ahead = guess(next);
                    open.push(Reverse((new + ahead, ahead, next.y, next.x)));
                }
            }
        }
        Err(Route::NoWay)
    }

    /// What the straight way between the middles of two cells costs, counted as `spent` is. `None` if something bars it.
    fn line(&self, a: IVec2, b: IVec2, step: f32) -> Option<f64> {
        let (side, d) = ((b - a).signum(), (b - a).abs());
        let (dx, dy) = (d.x as i64, d.y as i64);
        // The way is `end` long here, so that every edge of a cell is crossed at a whole number: nothing is rounded.
        let (mx, my) = (dx.max(1), dy.max(1));
        let end = 2 * mx * my;
        let (mut at, mut gone, mut sum) = (a, 0, 0);
        let (mut x, mut y) = (my, mx); // where the next edge is crossed, each way
        while at != b {
            let next = x.min(y);
            // Both at once: exactly through a corner. Along an axis the other "crossing" goes from a cell to itself.
            let to = at + side * ivec2((x == next) as i32, (y == next) as i32);
            if !self.passable(at, to, step) {
                return None;
            }
            sum += (next - gone) * self.cells.get(at).cost as i64;
            if x == next {
                x += 2 * my;
            }
            if y == next {
                y += 2 * mx;
            }
            (at, gone) = (to, next);
        }
        sum += (end - gone) * self.cells.get(b).cost as i64;
        // Multiplied first, or a line along an axis would come out a hair dearer than its own steps.
        Some(sum as f64 * ((dx * dx + dy * dy) as f64).sqrt() * (2 * STRAIGHT) as f64 / end as f64)
    }

    /// Joins cells of the way by straight lines that cost no more than what they replace, so a detour round dear ground
    /// stays. The farthest cell is leapt for: trying each in turn would take the square of a long path's length.
    fn straighten(&self, way: &[(IVec2, u64)], step: f32) -> Vec<IVec2> {
        let last = way.len() - 1;
        let mut kept = vec![way[0].0];
        let mut from = 0;
        while from < last {
            let (a, before) = way[from];
            let fits = |j: usize| self.line(a, way[j].0, step).is_some_and(|c| c <= (way[j].1 - before) as f64);
            // One step always fits.
            let (mut to, mut leap) = (from + 1, 1);
            while to < last && fits((to + leap).min(last)) {
                to = (to + leap).min(last);
                leap *= 2;
            }
            while leap > 1 {
                leap /= 2;
                if to < last && fits((to + leap).min(last)) {
                    to = (to + leap).min(last);
                }
            }
            kept.push(way[to].0);
            from = to;
        }
        kept
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rand::Rng;
    use glam::{vec2, vec3};
    use std::time::Instant;

    const OPEN: Cell = Cell { height: 0.0, cost: 1 };

    /// Rows of text up y from `corner`: `#` blocked, `.` cost 1, `~` cost 9, a digit a height with cost 1.
    fn map(corner: IVec2, rows: &[&str]) -> Grid {
        let cell = |c: u8| match c {
            b'#' => Cell::default(),
            b'.' => OPEN,
            b'~' => Cell { cost: 9, ..OPEN },
            _ => Cell { height: (c - b'0') as f32, cost: 1 },
        };
        let cells: Vec<Cell> = rows.iter().flat_map(|r| r.bytes().map(cell)).collect();
        let mut grid = Grid::new(1.0);
        grid.set(corner, rows[0].len(), &cells);
        grid
    }

    /// Across the origin, so that negative cells and page edges are in play.
    const AT: IVec2 = ivec2(-3, -2);

    /// From one cell of a map to another, both counted within it.
    fn find(grid: &Grid, a: (i32, i32), b: (i32, i32), step: f32) -> Route {
        let p = |(x, y)| (AT + ivec2(x, y)).as_vec2() + 0.5;
        grid.find(p(a), p(b), step, usize::MAX)
    }

    /// The cells of a way found, counted within the map.
    fn cells(route: Route) -> Vec<(i32, i32)> {
        let Route::Found(points) = route else { panic!("{route:?}") };
        points.iter().map(|p| (p.truncate().floor().as_ivec2() - AT).into()).collect()
    }

    #[test]
    fn goes_round_a_wall() {
        let grid = map(AT, &["......", "..#...", "..#...", "..#...", "..#...", "......"]);
        let Route::Found(points) = find(&grid, (0, 2), (5, 2), 0.0) else { panic!() };
        // The same bytes on every system the tests run on.
        let want = [(-2.5, 0.5), (-1.5, -1.5), (0.5, -1.5), (2.5, 0.5)].map(|(x, y)| vec3(x, y, 0.0));
        assert_eq!(points, want);
    }

    #[test]
    fn leaves_a_dead_end() {
        let grid = map(AT, &[".......", ".####..", "....#..", ".####..", ".......", ".###...", ".#.#...", ".###..."]);
        let way = cells(find(&grid, (3, 2), (6, 2), 0.0));
        assert!(way.len() > 2 && way.contains(&(0, 2)), "{way:?}");
        assert_eq!(find(&grid, (0, 0), (2, 6), 0.0), Route::NoWay, "walled in");
        assert_eq!(find(&grid, (1, 1), (0, 0), 0.0), Route::NoWay, "a blocked start");
        assert_eq!(find(&grid, (0, 0), (1, 1), 0.0), Route::NoWay, "a blocked goal");
        assert_eq!(find(&grid, (0, 0), (40, 0), 0.0), Route::NoWay, "never set");
        assert_eq!(grid.find(vec2(-2.9, -1.9), vec2(-2.1, -1.1), 0.0, 0), Route::Found(vec![vec3(-2.5, -1.5, 0.0)]));
    }

    #[test]
    fn cuts_no_corner() {
        let across = |rows| find(&map(AT, rows), (0, 0), (1, 1), 0.0);
        assert_eq!(across(&[".#", "#."]), Route::NoWay);
        assert_eq!(cells(across(&[".#", ".."])), [(0, 0), (0, 1), (1, 1)]);
    }

    #[test]
    fn climbs_no_more_than_the_step() {
        let stair = map(AT, &["0123"]);
        assert_eq!(cells(find(&stair, (0, 0), (3, 0), 1.0)), [(0, 0), (3, 0)]);
        assert_eq!(find(&stair, (0, 0), (3, 0), 0.9), Route::NoWay);
        assert_eq!(find(&stair, (3, 0), (0, 0), 0.9), Route::NoWay, "down as well");
        // A cliff beside the diagonal, then a pit: in both the way goes by the other corner or not at all.
        assert_eq!(cells(find(&map(AT, &["05", "00"]), (0, 0), (1, 1), 1.0)), [(0, 0), (0, 1), (1, 1)]);
        assert_eq!(cells(find(&map(AT, &["50", "55"]), (0, 0), (1, 1), 1.0)), [(0, 0), (0, 1), (1, 1)]);
        assert_eq!(find(&map(AT, &["05", "50"]), (0, 0), (1, 1), 1.0), Route::NoWay);
    }

    #[test]
    fn sees_changed_cells() {
        let mut grid = map(AT, &["..#..", "..#..", ".....", "..#.."]);
        let first = find(&grid, (0, 0), (4, 0), 0.0);
        grid.set(AT + ivec2(2, 2), 1, &[Cell::default()]);
        assert_eq!(find(&grid, (0, 0), (4, 0), 0.0), Route::NoWay);
        grid.set(AT + ivec2(2, 2), 1, &[OPEN]);
        assert_eq!(find(&grid, (0, 0), (4, 0), 0.0), first);
        grid.set(AT, 5, &[OPEN; 4]); // no whole row: nothing
        grid.set(AT, 0, &[OPEN]);
        assert_eq!(grid.cells.0.len(), 4);
        grid.set(AT, 5, &[Cell::default(); 20]);
        assert!(grid.cells.0.is_empty());
    }

    #[test]
    fn gives_up_at_the_limit() {
        let grid = map(AT, &["..........", "#########.", ".........."]);
        let (a, b) = (AT.as_vec2() + 0.5, AT.as_vec2() + vec2(0.5, 2.5));
        assert_eq!(grid.find(a, b, 0.0, 5), Route::GaveUp);
        assert!(matches!(grid.find(a, b, 0.0, 100), Route::Found(_)));
    }

    #[test]
    fn straightens_only_what_is_no_dearer() {
        let mut field = Grid::new(0.5);
        field.set(ivec2(-200, -100), 400, &vec![OPEN; 400 * 200]);
        let Route::Found(points) = field.find(vec2(-90.0, -40.0), vec2(90.0, 30.0), 0.0, usize::MAX) else { panic!() };
        assert_eq!(points.len(), 2, "{points:?}");
        let swamp = map(AT, &[".......", ".~~~~~.", ".~~~~~.", ".~~~~~.", "......."]);
        let way = cells(find(&swamp, (0, 2), (6, 2), 0.0));
        assert!(way.len() > 2 && way.iter().all(|&(x, y)| x == 0 || x == 6 || y == 0 || y == 4), "{way:?}");
    }

    const WIDE: i32 = 11;
    const HIGH: i32 = 9;

    fn random(rng: &mut Rng, heights: bool) -> Vec<Cell> {
        (0..WIDE * HIGH)
            .map(|_| Cell {
                height: if heights { rng.index(3) as f32 } else { 0.0 },
                cost: if rng.unit() < 0.25 { 0 } else { 1 + [0, 0, 0, 1, 8][rng.index(5)] },
            })
            .collect()
    }

    fn places() -> impl Iterator<Item = IVec2> {
        (0..WIDE * HIGH).map(|i| AT + ivec2(i % WIDE, i / WIDE))
    }

    /// `line` against plain geometry, on flat ground: it is barred just when its way touches a cell that is not
    /// walkable, a corner being touched by all four round it, and it costs what the lengths within the cells come to.
    #[test]
    fn a_line_crosses_what_geometry_says() {
        let mut rng = Rng::new(11);
        for _ in 0..50 {
            let mut grid = Grid::new(1.0);
            grid.set(AT, WIDE as usize, &random(&mut rng, false));
            for a in places() {
                for b in places() {
                    let d = (b - a).abs().as_i64vec2();
                    let (mx, my) = (d.x.max(1), d.y.max(1));
                    let end = 2 * mx * my;
                    // The part of the way within the column, or row, `n` cells on; nothing across an axis bounds it.
                    let within = |n: i64, d: i64, half: i64| {
                        if d > 0 { ((2 * n - 1) * half, (2 * n + 1) * half) } else { (0, end) }
                    };
                    let (mut open, mut sum) = (true, 0);
                    for i in 0..=d.x {
                        for j in 0..=d.y {
                            let (x, y) = (within(i, d.x, my), within(j, d.y, mx));
                            let (low, high) = (x.0.max(y.0).max(0), x.1.min(y.1).min(end));
                            if low <= high {
                                let cost = grid.cells.get(a + (b - a).signum() * ivec2(i as i32, j as i32)).cost;
                                open &= cost > 0;
                                sum += (high - low) * cost as i64;
                            }
                        }
                    }
                    let length = ((d.x * d.x + d.y * d.y) as f64).sqrt();
                    let want = open.then_some(sum as f64 * length * (2 * STRAIGHT) as f64 / end as f64);
                    // From a cell to itself it walks nothing, so a blocked one is not seen: no search asks that.
                    if a != b {
                        assert_eq!(grid.line(a, b, 0.0), want, "{a} to {b}");
                    }
                }
            }
        }
    }

    #[test]
    fn finds_the_cheapest_way() {
        let mut rng = Rng::new(7);
        let mut found = 0;
        for n in 0..200 {
            let ground = random(&mut rng, n % 2 == 0);
            let mut grid = Grid::new(1.0);
            grid.set(AT, WIDE as usize, &ground);
            let mut pieces = Grid::new(1.0);
            for (at, &cell) in places().zip(&ground).collect::<Vec<_>>().into_iter().rev() {
                pieces.set(at, 1, &[cell]);
            }
            let walkable: Vec<IVec2> = places().filter(|&at| grid.cells.get(at).cost > 0).collect();
            let (a, b) = (walkable[rng.index(walkable.len())], walkable[rng.index(walkable.len())]);
            let step = 1.0;

            // The true cost: relax every step there is until nothing changes.
            let mut spent = HashMap::from([(a, 0)]);
            let mut changed = true;
            while changed {
                changed = false;
                for at in places() {
                    let Some(&here) = spent.get(&at) else { continue };
                    for next in places().filter(|&p| p != at && (p - at).abs().max_element() == 1) {
                        if grid.passable(at, next, step) {
                            let length = if at.x == next.x || at.y == next.y { STRAIGHT } else { DIAGONAL };
                            let costs = grid.cells.get(at).cost as u64 + grid.cells.get(next).cost as u64;
                            let new = here + length * costs;
                            if spent.get(&next).is_none_or(|&old| new < old) {
                                spent.insert(next, new);
                                changed = true;
                            }
                        }
                    }
                }
            }

            let centre = |at: IVec2| at.as_vec2() + 0.5;
            let route = grid.find(centre(a), centre(b), step, usize::MAX);
            assert_eq!(route, pieces.find(centre(a), centre(b), step, usize::MAX), "map {n}");
            let Some(&best) = spent.get(&b) else {
                assert_eq!(route, Route::NoWay, "map {n}");
                continue;
            };
            found += 1;
            let way = grid.search(a, b, step, usize::MAX).unwrap();
            assert_eq!(way.last().unwrap().1 - 1, best, "map {n}");
            let Route::Found(points) = route else { panic!("map {n}: {route:?}") };
            let ends: Vec<IVec2> = points.iter().map(|p| p.truncate().floor().as_ivec2()).collect();
            assert_eq!((ends[0], ends[ends.len() - 1]), (a, b), "map {n}");
            let straight: f64 = ends.windows(2).map(|w| grid.line(w[0], w[1], step).expect("barred")).sum();
            assert!(straight <= best as f64, "map {n}: {straight} over {best}");
        }
        assert!(found > 100, "only {found} maps had a way");
    }

    #[test]
    #[ignore = "measures; prints"]
    fn measure_a_long_search() {
        const SIDE: i32 = 2048;
        const CHUNK: i32 = 64;
        fn fill(ground: impl Fn(IVec2) -> Cell) -> Grid {
            let mut grid = Grid::new(1.0);
            for cy in 0..SIDE / CHUNK {
                for cx in 0..SIDE / CHUNK {
                    let corner = ivec2(cx, cy) * CHUNK;
                    let chunk: Vec<Cell> =
                        (0..CHUNK * CHUNK).map(|i| ground(corner + ivec2(i % CHUNK, i / CHUNK))).collect();
                    grid.set(corner, CHUNK as usize, &chunk);
                }
            }
            grid
        }
        let millis = |from: Instant| from.elapsed().as_secs_f64() * 1e3;
        let search = |name: &str, grid: &Grid, limit: usize| {
            let from = Instant::now();
            let route = grid.find(Vec2::splat(0.5), Vec2::splat(SIDE as f32 - 0.5), 0.5, limit);
            let taken = millis(from);
            match route {
                Route::Found(points) => println!("{name}: {taken:.1} ms, {} points", points.len()),
                other => println!("{name}: {taken:.1} ms, {other:?}"),
            }
            taken
        };
        // The same for a cell on every run.
        let mut rng = Rng::new(3);
        let thrown: Vec<usize> = (0..SIDE * SIDE).map(|_| rng.index(900)).collect();
        let dice = |at: IVec2| thrown[(at.y * SIDE + at.x) as usize];
        // Room round both ends, or chance may close one in.
        let corner = |at: IVec2| at.max_element() < 8 || at.min_element() >= SIDE - 8;

        let from = Instant::now();
        let mut open = fill(|_| OPEN);
        println!("fill 2048x2048 by chunks of 64x64: {:.1} ms", millis(from));
        let from = Instant::now();
        open.set(ivec2(1000, 1000), 1, &[OPEN]);
        println!("change one cell: {:.4} ms", millis(from));
        search("open field", &open, usize::MAX);
        let walls = fill(|p| {
            let gap = if p.y / 16 % 2 == 0 { SIDE - 1 } else { 0 };
            if p.y % 16 == 8 && p.x != gap { Cell::default() } else { OPEN }
        });
        search("walls with gaps at alternate ends", &walls, usize::MAX);
        let rubble = fill(|p| if dice(p) < 270 && !corner(p) { Cell::default() } else { OPEN });
        search("30 in 100 blocked at random", &rubble, usize::MAX);
        let mud = fill(|p| Cell { cost: 1 + (dice(p) % 9) as u8, ..OPEN });
        search("random costs 1 to 9", &mud, usize::MAX);
        let walled = fill(|p| {
            let d = (IVec2::splat(SIDE - 1) - p).max_element();
            if d == 1 { Cell::default() } else { OPEN }
        });
        let flood = search("walled in goal, floods all", &walled, usize::MAX);
        println!("that flood: {:.0} ns a cell", flood * 1e6 / (SIDE as f64 * SIDE as f64));
        search("that flood with limit 20000", &walled, 20_000);
    }
}
