//! Helpers shared by the experiments.

/// Runs `resample` for `rounds` random draws with replacement and returns the sorted results.
/// `resample` receives a function that draws one index below `len`.
pub fn bootstrap(
    seed: u64,
    rounds: usize,
    len: usize,
    resample: impl Fn(&mut dyn FnMut() -> usize) -> f64,
) -> Vec<f64> {
    let mut state = seed;
    let mut draw = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 33) as usize) % len
    };
    let mut values: Vec<f64> = (0..rounds).map(|_| resample(&mut draw)).collect();
    values.sort_by(f64::total_cmp);
    values
}
