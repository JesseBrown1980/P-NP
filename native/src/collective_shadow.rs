//! CIPC155: registered line shadows on the ternary cube and exact reconstruction.
//! A finite observation model, not a historical Pi formula or general compression claim.
use crate::matrix::CELLS;

pub type Shadows = [[i128; 9]; 4];

fn bins(index: usize, axis: usize) -> [usize; 4] {
    let x = [index % 3, (index / 3) % 3, index / 9];
    let a = x[axis] * 3;
    let y = x[(axis + 1) % 3];
    let z = x[(axis + 2) % 3];
    [a + y, a + z, a + (z + 3 - y) % 3, a + (z + y) % 3]
}

/// Four registered parallel-line partitions in each of three affine planes.
pub fn observe(cells: &[i64; CELLS], axis: usize) -> Option<Shadows> {
    if axis >= 3 { return None; }
    let mut s = [[0i128; 9]; 4];
    for (i, &v) in cells.iter().enumerate() {
        for (row, b) in s.iter_mut().zip(bins(i, axis)) {
            row[b] += i128::from(v);
        }
    }
    Some(s)
}

/// Four line sums through a point count that point four times and each other
/// point in its plane once. Refuse inconsistent, out-of-range or nonintegral data.
pub fn reconstruct(s: &Shadows, axis: usize) -> Option<[i64; CELLS]> {
    if axis >= 3 { return None; }
    let lo = 3 * i128::from(i64::MIN);
    let hi = 3 * i128::from(i64::MAX);
    if s.iter().flatten().any(|v| !(lo..=hi).contains(v)) { return None; }
    let mut out = [0i64; CELLS];
    for (i, v) in out.iter_mut().enumerate() {
        let b = bins(i, axis);
        let base = (b[0] / 3) * 3;
        let total: i128 = s[0][base..base + 3].iter().sum();
        let sum: i128 = s.iter().zip(b).map(|(r, j)| r[j]).sum();
        let n = sum - total;
        if n % 3 != 0 { return None; }
        *v = i64::try_from(n / 3).ok()?;
    }
    if observe(&out, axis).as_ref() == Some(s) { Some(out) } else { None }
}

/// One registered line-sum channel can evolve the original three positive
/// coordinate increments without reconstructing any of the 27 source cells.
pub fn play_channel(input: &[i128; 9], axis: usize, channel: usize) -> Option<[i128; 9]> {
    if axis >= 3 || channel >= 4 { return None; }
    let mut out = [0i128; 9];
    let steps = [1, 3, 9];
    for (i, &v) in input.iter().enumerate() {
        for step in steps {
            let delta = bins(step, axis)[channel];
            let j = 3 * ((i / 3 + delta / 3) % 3) + (i % 3 + delta % 3) % 3;
            out[j] = out[j].checked_add(v)?;
        }
    }
    Some(out)
}

/// Third-seat witness: two independent plane registrations must agree cellwise.
pub fn reconcile(a: &Shadows, axis_a: usize, b: &Shadows, axis_b: usize)
    -> Option<[i64; CELLS]> {
    if axis_a == axis_b { return None; }
    let x = reconstruct(a, axis_a)?;
    let y = reconstruct(b, axis_b)?;
    (x == y).then_some(x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matrix::Matrix;

    fn axis_sums(cells: &[i64; CELLS]) -> [[i128; 9]; 3] {
        let mut s = [[0; 9]; 3];
        for (i, &v) in cells.iter().enumerate() {
            let x = [i % 3, i / 3 % 3, i / 9];
            for (axis, row) in s.iter_mut().enumerate() {
                row[3 * x[(axis + 1) % 3] + x[(axis + 2) % 3]] += i128::from(v);
            }
        }
        s
    }

    #[test]
    fn three_axial_shadows_do_not_identify_a_cube() {
        let zero = [0; CELLS];
        let h = [1, -1, 0];
        let ghost = std::array::from_fn(|i| h[i % 3] * h[i / 3 % 3] * h[i / 9]);
        assert_ne!(ghost, zero);
        assert_eq!(axis_sums(&zero), axis_sums(&ghost));
        assert_ne!(observe(&zero, 0), observe(&ghost, 0));
        assert_eq!(reconstruct(&observe(&ghost, 0).unwrap(), 0), Some(ghost));
    }

    #[test]
    fn generating_rule_transfers_to_shadow() {
        let mut comparisons = 0;
        for seed in 0..27i64 {
            let mut cube = std::array::from_fn(|i| {
                let k = i as i64 + 1;
                (seed * k * k + 17 * k * k * k) % 997 - 498
            });
            let mut shadows = std::array::from_fn::<_, 3, _>(|axis| observe(&cube, axis).unwrap());
            for t in 1..=20 {
                let mut next = [0i64; CELLS];
                for (i, &v) in cube.iter().enumerate() {
                    let x = [i % 3, i / 3 % 3, i / 9];
                    for (axis, step) in [1, 3, 9].iter().enumerate() {
                        let j = if x[axis] == 2 { i - 2 * step } else { i + step };
                        next[j] += v;
                    }
                }
                cube = next;
                for (axis, channels) in shadows.iter_mut().enumerate() {
                    for (channel, v) in channels.iter_mut().enumerate() {
                        *v = play_channel(v, axis, channel).unwrap();
                    }
                    if t == 9 || t == 20 {
                        assert_eq!(Some(*channels), observe(&cube, axis));
                        comparisons += 36;
                    }
                }
            }
        }
        assert_eq!(comparisons, 5_832);
        // A nonlinear rule need not descend to a shadow: the ghost and zero
        // have the same axial line sums, but squaring distinguishes them.
        let h = [1, -1, 0];
        let ghost = std::array::from_fn(|i| h[i % 3] * h[i / 3 % 3] * h[i / 9]);
        assert_eq!(axis_sums(&ghost), axis_sums(&[0; CELLS]));
        assert_ne!(axis_sums(&ghost.map(|v| v * v)), axis_sums(&[0; CELLS]));
        assert_eq!(play_channel(&[i128::MAX; 9], 0, 0), None);
        println!("CIPC156|steps=9_20|shadow_values={comparisons}|nonlinear_fiber_control=REJECTED|PASS");
    }

    #[test]
    fn exact_collective_reconstruction() {
        let mut rooms = Vec::new();
        for n in [3, 9, 27, 81] {
            rooms.extend_from_slice(Matrix::generated(n).unwrap().rooms());
        }
        // Held-out nonlinear integer patterns, rather than only affine source rooms.
        for seed in 0..243i64 {
            rooms.push(std::array::from_fn(|i| {
                let k = i as i64 + 1;
                (seed * k * k + 17 * k * k * k + seed * seed * k) % 997 - 498
            }));
        }
        let (mut cells, mut mutations, mut pairs) = (0, 0, 0);
        for a in &rooms {
            let s = std::array::from_fn::<_, 3, _>(|axis| observe(a, axis).unwrap());
            for (axis, v) in s.iter().enumerate() {
                assert_eq!(reconstruct(v, axis), Some(*a));
                cells += CELLS;
                for (d, row) in v.iter().enumerate() {
                    for (i, _) in row.iter().enumerate() {
                        let mut corrupt = *v;
                        corrupt[d][i] += 1;
                        assert_eq!(reconstruct(&corrupt, axis), None);
                        mutations += 1;
                    }
                }
                let other = (axis + 1) % 3;
                assert_eq!(reconcile(v, axis, &s[other], other), Some(*a));
                let mut changed = *a;
                changed[0] += 1;
                let coherent_wrong = observe(&changed, other).unwrap();
                assert_eq!(reconcile(v, axis, &coherent_wrong, other), None);
                pairs += 1;
            }
        }
        assert_eq!((rooms.len(), cells, mutations, pairs), (363, 29_403, 39_204, 1_089));
        assert_eq!(observe(&[0; CELLS], 3), None);
        assert_eq!(reconstruct(&[[i128::MAX; 9]; 4], 0), None);
        assert_eq!(reconcile(&[[0; 9]; 4], 0, &[[0; 9]; 4], 0), None);
        println!("CIPC155|rooms=363|cells={cells}|single_shadow_mutations={mutations}|independent_registration_conflicts={pairs}|PASS");
    }
}
