//! The simulator's pseudo-random number generator — a bit-exact port of the
//! Park–Miller "minimal standard" generator in `run.c:32-43`.
//!
//! This is **not** libc `rand()`. Spin uses its own portable generator so that a
//! given `-n<seed>` reproduces the same run on any platform. Every
//! nondeterministic choice (which `if`/`do` option, which process to schedule,
//! which rendezvous partner) is `Rand() % k`, so this sequence determines the
//! entire execution path — it must match the oracle exactly.

/// Park–Miller PRNG. `Seed` is a `long` in C; we use `i64` (the arithmetic stays
/// within `i64` since `16807 * (seed % 127773)` is at most ~2.1e9).
#[derive(Debug, Clone)]
pub struct Rng {
    seed: i64,
}

impl Rng {
    /// `Srand(s)` (`run.c:33`): seed the generator. `-n<N>` passes `N` here.
    pub fn new(seed: u32) -> Self {
        Rng { seed: seed as i64 }
    }

    /// `Rand()` (`run.c:38`): advance and return the next value in `[1,
    /// 2147483646]`.
    pub fn rand(&mut self) -> i64 {
        self.seed = 16807 * (self.seed % 127773) - 2836 * (self.seed / 127773);
        if self.seed <= 0 {
            self.seed += 2147483647;
        }
        self.seed
    }

    /// `Rand() % k` — the form used at every choice point (`sched.c:441/461/800`,
    /// `run.c:176`). `k` must be > 0.
    pub fn rand_mod(&mut self, k: i64) -> i64 {
        self.rand() % k
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_c_oracle_seed1() {
        // Ground truth from a C harness compiled with the exact run.c formula.
        let mut r = Rng::new(1);
        let got: Vec<i64> = (0..12).map(|_| r.rand()).collect();
        assert_eq!(
            got,
            vec![
                16807, 282475249, 1622650073, 984943658, 1144108930, 470211272, 101027544,
                1457850878, 1458777923, 2007237709, 823564440, 1115438165,
            ]
        );
    }

    #[test]
    fn matches_c_oracle_seed123() {
        let mut r = Rng::new(123);
        let got: Vec<i64> = (0..8).map(|_| r.rand()).collect();
        assert_eq!(
            got,
            vec![
                2067261, 384717275, 2017463455, 888985702, 1138961335, 2001411634, 1688969677,
                1074515293,
            ]
        );
    }

    #[test]
    fn rand_mod_matches_oracle() {
        // `Rand()%3` for seed 1 — the choice-point form.
        let mut r = Rng::new(1);
        let got: Vec<i64> = (0..12).map(|_| r.rand_mod(3)).collect();
        assert_eq!(got, vec![1, 1, 2, 2, 1, 2, 0, 2, 2, 1, 0, 2]);
    }
}
