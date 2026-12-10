// Finite demonic do-loop. Each row mask lists all enabled successors.
fn preconditions(edges: &[u64], post: u64) -> Option<(u64, u64)> {
    if edges.len() >= 64 {
        return None;
    }
    let universe = (1u64 << edges.len()) - 1;
    if (post & !universe) != 0 || edges.iter().any(|row| row & !universe != 0) {
        return None;
    }
    let fixed_point = |mut current: u64| loop {
        let mut new = 0;
        for (i, &row) in edges.iter().enumerate() {
            let state = 1u64 << i;
            if if row == 0 { post & state != 0 } else { row & !current == 0 } {
                new |= state;
            }
        }
        if new == current {
            return current;
        }
        current = new;
    };
    Some((fixed_point(0), fixed_point(universe)))
}

fn main() {
    let (wp, wlp) = preconditions(&[0b011, 0b100, 0], 0b100).unwrap();
    println!("wp={wp:03b} wlp={wlp:03b}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outcomes(edges: &[u64], post: u64, i: usize, ancestors: u64) -> (bool, bool) {
        let state = 1u64 << i;
        if ancestors & state != 0 {
            return (false, true); // Found an infinite execution witness.
        }
        if edges[i] == 0 {
            return (post & state != 0, post & state != 0);
        }
        (0..edges.len()).filter(|&j| edges[i] & (1u64 << j) != 0)
            .map(|j| outcomes(edges, post, j, ancestors | state))
            .fold((true, true), |(p, l), (q, m)| (p && q, l && m))
    }

    #[test]
    fn all_three_state_graphs_and_postconditions() {
        for graph in 0..512 {
            let edges = [graph & 7, (graph >> 3) & 7, (graph >> 6) & 7];
            for post in 0..8 {
                let (wp, wlp) = preconditions(&edges, post).unwrap();
                for i in 0..3 {
                    assert_eq!((wp & (1 << i) != 0, wlp & (1 << i) != 0),
                               outcomes(&edges, post, i, 0));
                }
            }
        }
    }

    #[test]
    fn handles_empty_state_space_and_rejects_bad_masks() {
        assert_eq!(preconditions(&[], 0), Some((0, 0)));
        assert_eq!(preconditions(&[], 1), None);
        assert_eq!(preconditions(&[2], 0), None);
        assert_eq!(preconditions(&[0; 64], 0), None);
    }

    #[test]
    fn correct_exit_and_possible_divergence() {
        assert_eq!(preconditions(&[0b011, 0b100, 0], 0b100), Some((0b110, 0b111)));
        assert_eq!(preconditions(&[0b011, 0b100, 0], 0), Some((0, 0)));
    }
}
