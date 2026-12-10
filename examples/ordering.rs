use std::cmp::Ordering;

fn next_order(values: &mut [i32]) -> bool {
    let Some(i) = values.windows(2).rposition(|w| w[0] < w[1]) else {
        return false;
    };
    let j = values.iter().rposition(|&v| v > values[i]).unwrap();
    values.swap(i, j);
    values[i + 1..].reverse();
    true
}

fn partition(values: &mut [i32], pivot: i32) -> (usize, usize) {
    let (mut lo, mut cursor, mut hi) = (0, 0, values.len());
    while cursor < hi {
        match values[cursor].cmp(&pivot) {
            Ordering::Less => {
                values.swap(lo, cursor);
                lo += 1;
                cursor += 1;
            }
            Ordering::Greater => {
                hi -= 1;
                values.swap(hi, cursor);
            }
            Ordering::Equal => cursor += 1,
        }
    }
    (lo, hi)
}

fn line(values: impl IntoIterator<Item = i32>) -> String {
    values.into_iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" ")
}

fn main() {
    let mut values = [1, 3, 3, 2];
    assert!(next_order(&mut values));
    println!("{}", line(values));
    let (lo, hi) = partition(&mut values, 2);
    println!("{}", line([lo as i32, hi as i32].into_iter().chain(values)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn agrees_with_finite_specification() {
        for n in 0..=6 {
            let mut families: BTreeMap<Vec<i32>, Vec<Vec<i32>>> = BTreeMap::new();
            for mask in 0..3i32.pow(n) {
                let values: Vec<_> = (0..n).rev().map(|i| (mask / 3i32.pow(i)) % 3).collect();
                let mut key = values.clone();
                key.sort_unstable();
                families.entry(key.clone()).or_default().push(values.clone());
                for pivot in -1..=3 {
                    let mut got = values.clone();
                    let (a, b) = partition(&mut got, pivot);
                    assert!(got[..a].iter().all(|&v| v < pivot));
                    assert!(got[a..b].iter().all(|&v| v == pivot));
                    assert!(got[b..].iter().all(|&v| v > pivot));
                    got.sort_unstable();
                    assert_eq!(got, key);
                }
            }
            for family in families.values() {
                for (i, values) in family.iter().enumerate() {
                    let mut got = values.clone();
                    let changed = next_order(&mut got);
                    let expected = family.get(i + 1);
                    assert_eq!(changed, expected.is_some());
                    assert_eq!(&got, expected.unwrap_or(values));
                }
            }
        }
    }
}
