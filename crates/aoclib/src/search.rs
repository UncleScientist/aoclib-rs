use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::ops::Add;

/// Bredth First Search
pub fn bfs<T, S>(
    start: &T,
    neighbors: impl Fn(&T) -> Vec<T>,
    is_end: impl Fn(&T) -> bool,
) -> Option<S>
where
    T: Clone + Hash + Eq,
    S: Copy + From<u8> + Ord + Add<Output = S>,
{
    let zero: S = 0u8.into();
    let one: S = 1u8.into();
    let mut queue = VecDeque::from([(zero, start.clone())]);
    let mut visited = HashSet::new();

    while let Some((dist, entry)) = queue.pop_front() {
        if is_end(&entry) {
            return Some(dist);
        }
        if visited.insert(entry.clone()) {
            for neighbor in neighbors(&entry) {
                queue.push_back((dist + one, neighbor));
            }
        }
    }

    None
}

/// Uniform Cost Search
pub fn ucs<T, S>(
    start: &T,
    neighbors: impl Fn(&T) -> Vec<(T, S)>,
    is_end: impl Fn(&T) -> bool,
) -> Option<(T, S)>
where
    T: Clone + Hash + Eq,
    S: Copy + From<u8> + Ord + Add<Output = S>,
{
    let zero: S = 0u8.into();
    let mut queue = BTreeMap::from([(zero, HashSet::from([start.clone()]))]);
    let mut visited = HashSet::new();
    let mut dist = HashMap::new();

    dist.insert(start.clone(), Some(zero));

    while let Some((time, pos_list)) = queue.pop_first() {
        for pos in pos_list.iter() {
            if is_end(pos) {
                return Some((pos.clone(), time));
            }
            if visited.insert(pos.clone()) {
                for (new_pos, cost) in neighbors(pos) {
                    let new_time = time + cost;
                    let dist_entry = dist.entry(new_pos.clone()).or_insert(None);
                    if let Some(dist_time) = dist_entry {
                        if new_time >= *dist_time {
                            continue;
                        }

                        if let Some(qentry) = queue.get_mut(dist_time) {
                            qentry.remove(pos);
                        }
                    }
                    *dist_entry = Some(new_time);
                    queue.entry(new_time).or_default().insert(new_pos);
                }
            }
        }
    }

    None
}

/// A* Search
pub fn astar_vec<T, S>(
    start: &T,
    neighbors: impl Fn(&T) -> Vec<(T, S)>,
    heuristic: impl Fn(&T) -> S,
    is_end: impl Fn(&T) -> bool,
) -> Option<(T, S)>
where
    T: Clone + Hash + Eq,
    S: Copy + From<u8> + Ord + Add<Output = S>,
{
    let zero: S = 0u8.into();
    let mut queue = BTreeMap::from([((zero, zero), HashSet::from([start.clone()]))]);
    let mut visited = HashSet::new();
    let mut dist = HashMap::new();

    dist.insert(start.clone(), Some(zero));

    while let Some(((h, time), pos_list)) = queue.pop_first() {
        for pos in pos_list.iter() {
            if is_end(pos) {
                return Some((pos.clone(), time));
            }
            if visited.insert(pos.clone()) {
                for (new_pos, cost) in neighbors(pos) {
                    let new_time = time + cost;
                    let new_h = new_time + heuristic(&new_pos);
                    let dist_entry = dist.entry(new_pos.clone()).or_insert(None);
                    if let Some(dist_time) = dist_entry {
                        if new_time >= *dist_time {
                            continue;
                        }

                        if let Some(qentry) = queue.get_mut(&(h, *dist_time)) {
                            qentry.remove(pos);
                        }
                    }
                    *dist_entry = Some(new_time);
                    queue.entry((new_h, new_time)).or_default().insert(new_pos);
                }
            }
        }
    }

    None
}

pub fn astar<T, S, I>(
    start: &T,
    mut neighbors: impl FnMut(&T) -> I,
    heuristic: impl Fn(&T) -> S,
    is_end: impl Fn(&T) -> bool,
) -> Option<(T, S)>
where
    T: Clone + Hash + Eq + Ord,
    S: Copy + From<u8> + Ord + Add<Output = S>,
    I: IntoIterator<Item = (T, S)>,
{
    let zero: S = 0u8.into();

    let mut heap = BinaryHeap::new();
    let mut dist = HashMap::new();

    heap.push(Reverse((heuristic(start), zero, start.clone())));
    dist.insert(start.clone(), zero);

    while let Some(Reverse((_, time, pos))) = heap.pop() {
        if is_end(&pos) {
            return Some((pos, time));
        }

        if let Some(&best_time) = dist.get(&pos) {
            if time > best_time {
                continue;
            }
        }

        for (new_pos, cost) in neighbors(&pos) {
            let new_time = time + cost;

            if dist.get(&new_pos).map_or(true, |&t| new_time < t) {
                dist.insert(new_pos.clone(), new_time);
                let new_h = new_time + heuristic(&new_pos);
                heap.push(Reverse((new_h, new_time, new_pos)));
            }
        }
    }

    None
}

pub trait Nodes {
    fn get_value(&self, row: usize, col: usize) -> usize;
    fn get_width(&self) -> usize;
    fn get_height(&self) -> usize;
}

pub trait Searcher {
    fn moves<N: Nodes>(&self, nodes: &N) -> Vec<Self>
    where
        Self: Sized;
    fn is_win_state<N: Nodes>(&self, nodes: &N) -> bool;
    fn cost<N: Nodes>(&self, nodes: &N) -> usize;
}

pub fn astar_search<N: Nodes, T: Searcher + Clone + Eq + Hash, H: Fn(&T) -> usize>(
    start: &T,
    heuristic: H,
    nodes: &N,
) -> Option<(T, usize)> {
    let mut open_set = HashSet::new();
    open_set.insert(start.clone());

    let mut gscore = HashMap::new();
    gscore.insert(start.clone(), 0);

    let mut fscore = HashMap::new();
    fscore.insert(start.clone(), heuristic(start));

    while !open_set.is_empty() {
        let current = open_set
            .iter()
            .min_by(|a, b| fscore.get(a).unwrap().cmp(fscore.get(b).unwrap()))
            .unwrap()
            .clone();
        if current.is_win_state(nodes) {
            let dist = *gscore.get(&current).unwrap();
            return Some((current, dist));
        }

        open_set.remove(&current);

        for neighbor in current.moves(nodes) {
            let tentative_gscore = gscore.get(&current).unwrap() + neighbor.cost(nodes);
            if tentative_gscore < *gscore.entry(neighbor.clone()).or_insert(usize::MAX) {
                gscore.insert(neighbor.clone(), tentative_gscore);
                fscore.insert(neighbor.clone(), tentative_gscore + heuristic(&neighbor));
                open_set.insert(neighbor);
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_astar_grid_with_vec() {
        let start = (0isize, 0isize);
        let goal = (2isize, 2isize);

        let result = astar(
            &start,
            |&(x, y)| {
                let mut neighbors = Vec::new();
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let nx = x + dx;
                    let ny = y + dy;
                    // Boundary check for a 3x3 grid (0..=2)
                    if (0..=2).contains(&nx) && (0..=2).contains(&ny) {
                        neighbors.push(((nx, ny), 1)); // cost is 1 per step
                    }
                }
                neighbors
            },
            |&(x, y)| {
                // Manhattan distance heuristic
                (goal.0 - x).abs() + (goal.1 - y).abs()
            },
            |pos| *pos == goal,
        );

        assert!(result.is_some());
        let (final_pos, total_cost) = result.unwrap();
        assert_eq!(final_pos, goal);
        assert_eq!(total_cost, 4); // 2 steps right, 2 steps down = 4 total cost
    }

    #[test]
    fn test_astar_lazy_iterator() {
        // Test a linear path where neighbors are generated lazily using iterator adaptors.
        // Goal is to reach 10 starting from 0, with steps of +1 or +2 (each costing 1).
        let start = 0;
        let goal = 10;

        let result = astar(
            &start,
            |&n| {
                [n + 1, n + 2]
                    .into_iter()
                    .filter(move |&next| next <= goal)
                    .map(|next| (next, 1))
            },
            |&n| goal - n, // Heuristic: remaining difference
            |&n| n == goal,
        );

        assert_eq!(result, Some((10, 5)));
    }
}
