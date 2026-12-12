/// Jumlah kuadrat berulang: P^(2^48) cukup untuk menyatu pada rantai yang lambat.
const SQUARINGS: usize = 48;
/// Batas selisih dua kolom agar dianggap menyatu ke distribusi yang sama.
const COLUMN_TOLERANCE: f64 = 1e-9;
pub type Distribution<const N: usize = 2> = [f64; N];
pub type Transition<const N: usize = 2> = [Distribution<N>; N];

/// Multiply a column-stochastic transition matrix by a column distribution.
/// Entry [destination][source] is the probability of moving from source to destination.
pub fn advance<const N: usize>(
    distribution: Distribution<N>,
    transition: Transition<N>,
) -> Distribution<N> {
    let mut next = [0.0; N];
    for destination in 0..N {
        for source in 0..N {
            next[destination] += transition[destination][source] * distribution[source];
        }
    }
    next
}

/// Find a stationary distribution of a two-state chain by power iteration.
/// A chain with two absorbing states keeps the uniform starting distribution.
pub fn stationary(transition: Transition) -> Distribution {
    // Iterasi pangkat dipercepat: kuadratkan P berulang kali (P, P^2, P^4, ...).
    // Tiap kolom P^k sama dengan P^k dikali vektor basis, jadi advance() dipakai ulang.
    let mut power = transition;
    for _ in 0..SQUARINGS {
        let mut next = [[0.0; 2]; 2];
        for column in 0..2 {
            let source = [power[0][column], power[1][column]];
            let product = advance(source, power);
            // Normalisasi kolom agar galat pembulatan tidak membesar tiap kuadrat.
            let total = product[0] + product[1];
            next[0][column] = product[0] / total;
            next[1][column] = product[1] / total;
        }
        power = next;
    }
    let first = [power[0][0], power[1][0]];
    let second = [power[0][1], power[1][1]];
    // Rantai periodik atau identitas: kolom tidak menyatu, pakai distribusi seragam.
        if (first[0] - second[0]).abs() > COLUMN_TOLERANCE
        || (first[1] - second[1]).abs() > COLUMN_TOLERANCE
    {
        return [0.5, 0.5];
    }
    let total = first[0] + first[1];
    [first[0] / total, first[1] / total]
}

/// Sample a state and return the updated RNG seed along with the state index.
/// The wrapping arithmetic makes the same seed reproducible on native and WASM.
pub fn sample<const N: usize>(distribution: Distribution<N>, seed: u32) -> (usize, u32) {
    assert!(N > 0, "sampling requires a nonempty distribution");
    let next_seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    let draw = f64::from(next_seed) / 4_294_967_296.0;
    let mut cumulative = 0.0;
    for (state, probability) in distribution.into_iter().enumerate() {
        cumulative += probability;
        if draw < cumulative {
            return (state, next_seed);
        }
    }
    // A normalized distribution can sum to slightly less than 1 after rounding.
    (N - 1, next_seed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLASSROOM: Transition = [[0.8, 0.3], [0.2, 0.7]];
    // Source 0 transitions to (0.8, 0.2) and source 1 to (0.6, 0.4).
    const REFERENCE: Transition = [[0.8, 0.6], [0.2, 0.4]];

    fn assert_distribution(actual: Distribution, expected: Distribution) {
        for (actual, expected) in actual.into_iter().zip(expected) {
            assert!((actual - expected).abs() < 1e-12, "{actual} vs {expected}");
        }
    }

    #[test]
    fn advances_reference_distribution() {
        assert_distribution(advance([1.0, 0.0], REFERENCE), [0.8, 0.2]);
        assert_distribution(advance([0.8, 0.2], REFERENCE), [0.76, 0.24]);
        assert_distribution(advance([0.8, 0.2], CLASSROOM), [0.7, 0.3]);
    }

    #[test]
    fn reference_stationary_distribution_is_a_fixed_point() {
        let distribution = stationary(REFERENCE);
        assert_distribution(distribution, [0.75, 0.25]);
        assert_distribution(advance(distribution, REFERENCE), distribution);
        let distribution = stationary(CLASSROOM);
        assert_distribution(distribution, [0.6, 0.4]);
        assert_distribution(advance(distribution, CLASSROOM), distribution);
    }

    #[test]
    fn handles_absorbing_periodic_and_slow_chains() {
        assert_distribution(stationary([[1.0, 0.5], [0.0, 0.5]]), [1.0, 0.0]);
        assert_distribution(
            stationary([[1.0 - 1e-8, 3e-8], [1e-8, 1.0 - 3e-8]]),
            [0.75, 0.25],
        );
        assert_eq!(stationary([[1.0, 0.0], [0.0, 1.0]]), [0.5, 0.5]);
        assert_eq!(stationary([[0.0, 1.0], [1.0, 0.0]]), [0.5, 0.5]);
    }

    #[test]
    fn sampling_uses_the_distribution_and_threads_the_seed() {
        assert_eq!(sample([0.2, 0.8], 0), (1, 1_013_904_223));
        assert_eq!(sample([0.8, 0.2], 0), (0, 1_013_904_223));
        let (_, seed) = sample([0.0, 1.0], 0);
        assert_eq!(sample([1.0, 0.0], seed), (0, 1_196_435_762));
    }
}

#[cfg(test)]
mod tests_anin {
    use super::*;

    const CUACA: Transition<3> = [[0.70, 0.25, 0.10], [0.25, 0.50, 0.35], [0.05, 0.25, 0.55]];

    #[test]
    fn advance_cuaca_memilih_kolom_dan_menjaga_jumlah_satu() {
        let dari_cerah = advance([1.0, 0.0, 0.0], CUACA);
        assert!((dari_cerah[0] - 0.70).abs() < 1e-12);
        assert!((dari_cerah[1] - 0.25).abs() < 1e-12);
        assert!((dari_cerah[2] - 0.05).abs() < 1e-12);
        let campuran = advance([0.2, 0.3, 0.5], CUACA);
        assert!((campuran.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn stationary_matriks_seragam_dan_jumlahnya_satu() {
        let seragam = stationary([[0.5, 0.5], [0.5, 0.5]]);
        assert!((seragam[0] - 0.5).abs() < 1e-12 && (seragam[1] - 0.5).abs() < 1e-12);
        let pi = stationary([[0.8, 0.3], [0.2, 0.7]]);
        assert!((pi[0] + pi[1] - 1.0).abs() < 1e-12);
    }

    #[test]
    fn sample_reprodusibel_dan_mendekati_distribusi() {
        assert_eq!(sample([0.3, 0.7], 42), sample([0.3, 0.7], 42));
        let (mut seed, mut nol) = (7_u32, 0);
        for _ in 0..1000 {
            let (state, berikutnya) = sample([0.3, 0.7], seed);
            seed = berikutnya;
            if state == 0 {
                nol += 1;
            }
        }
        assert!((250..=350).contains(&nol), "state 0 muncul {nol} kali");
    }
}