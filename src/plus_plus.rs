use rand::distr::{weighted::WeightedIndex, Distribution};
use rand::Rng;

/// k-means++ centroid initialization.
///
/// # Panics
///
/// Panics if buffer is empty.
///
/// # Reference
///
/// Based on Section 2.2 from `k-means++: The Advantages of Careful Seeding` by
/// Arthur and Vassilvitskii (2007).
pub fn init_plus_plus<C: crate::Calculate + Clone>(
    k: usize,
    mut rng: &mut impl Rng,
    buf: &[C],
    centroids: &mut Vec<C>,
) {
    if k == 0 {
        return;
    }
    let len = buf.len();
    assert!(len > 0);

    let preexisting = centroids.len();

    // Choose first centroid at random, uniform sampling from input buffer
    centroids.push(buf.get(rng.random_range(0..len)).unwrap().to_owned());

    if k == 1 {
        return;
    }

    let mut min_dists: Vec<f32> = vec![f32::MAX; len];
    if preexisting > 0 {
        for (b, min_dist) in buf.iter().zip(min_dists.iter_mut()) {
            let mut min = f32::MAX;
            for cent in &centroids[..preexisting] {
                let diff = C::difference(b, cent);
                if diff < min {
                    min = diff;
                }
            }
            *min_dist = min;
        }
    }

    // Pick a new centroid with weighted probability of `D(x)^2 / sum(D(x)^2)`,
    // where `D(x)^2` is the distance to the closest centroid
    for _ in 1..k {
        let last_cent = centroids.last().unwrap();

        // Update each point's nearest squared distance against the newly added centroid
        let mut sum = 0.0;
        for (b, min_dist) in buf.iter().zip(min_dists.iter_mut()) {
            let diff = C::difference(b, last_cent);
            let prev = *min_dist;
            let next = if diff < prev { diff } else { prev };
            *min_dist = next;
            sum += next;
        }

        // If centroids match all colors, return early
        if !sum.is_normal() {
            return;
        }

        // Choose next centroid based on D^2 / sum weights without a second buffer
        let sampler = WeightedIndex::new(min_dists.iter().map(|&d| d / sum)).unwrap();
        centroids.push(buf.get(sampler.sample(&mut rng)).unwrap().to_owned());
    }
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Scalar(f32);

    impl crate::Calculate for Scalar {
        fn get_closest_centroid(_: &[Self], _: &[Self], _: &mut Vec<u8>) {}
        fn recalculate_centroids(_: &mut impl Rng, _: &[Self], _: &mut [Self], _: &[u8]) {}
        fn check_loop(_: &[Self], _: &[Self]) -> f32 {
            0.0
        }
        fn create_random(rng: &mut impl Rng) -> Self {
            Scalar(rng.random_range(0.0..=100.0))
        }
        fn difference(c1: &Self, c2: &Self) -> f32 {
            let d = c1.0 - c2.0;
            d * d
        }
    }

    fn reference_init_plus_plus<C: crate::Calculate + Clone>(
        k: usize,
        mut rng: &mut impl Rng,
        buf: &[C],
        centroids: &mut Vec<C>,
    ) {
        if k == 0 {
            return;
        }
        let len = buf.len();
        assert!(len > 0);

        let mut weights: Vec<f32> = vec![0.0; len];
        centroids.push(buf.get(rng.random_range(0..len)).unwrap().to_owned());

        for _ in 1..k {
            let mut sum = 0.0;
            for (b, dist) in buf.iter().zip(weights.iter_mut()) {
                let mut min = f32::MAX;
                for cent in centroids.iter() {
                    let diff = C::difference(b, cent);
                    if diff < min {
                        min = diff;
                    }
                }
                *dist = min;
                sum += min;
            }

            if !sum.is_normal() {
                return;
            }

            weights.iter_mut().for_each(|x| *x /= sum);
            let sampler = WeightedIndex::new(&weights).unwrap();
            centroids.push(buf.get(sampler.sample(&mut rng)).unwrap().to_owned());
        }
    }

    #[test]
    fn init_plus_plus_respects_preexisting_centroids() {
        let buf = [Scalar(0.0), Scalar(10.0), Scalar(100.0)];
        let mut rng_actual = ChaCha8Rng::seed_from_u64(42);
        let mut rng_expected = ChaCha8Rng::seed_from_u64(42);

        // When all buffer points are already covered by pre-existing centroids,
        // D(x)^2 is zero for every point and initialization returns after the
        // initial random pick.
        let mut actual = buf.to_vec();
        let mut expected = buf.to_vec();
        init_plus_plus(3, &mut rng_actual, &buf, &mut actual);
        reference_init_plus_plus(3, &mut rng_expected, &buf, &mut expected);
        assert_eq!(actual, expected);
    }

    #[test]
    fn init_plus_plus_parity_with_and_without_preexisting_centroids() {
        let buf: Vec<Scalar> = (0u16..64).map(|i| Scalar(f32::from(i) * 1.75)).collect();

        for seed in 0..8u64 {
            for &k in &[0usize, 1, 2, 5, 8] {
                for pre in [
                    vec![],
                    vec![Scalar(0.0)],
                    vec![Scalar(0.0), Scalar(50.0)],
                    vec![Scalar(10.5), Scalar(70.0), Scalar(110.25)],
                ] {
                    let mut rng_actual = ChaCha8Rng::seed_from_u64(seed);
                    let mut rng_expected = ChaCha8Rng::seed_from_u64(seed);
                    let mut actual = pre.clone();
                    let mut expected = pre;

                    init_plus_plus(k, &mut rng_actual, &buf, &mut actual);
                    reference_init_plus_plus(k, &mut rng_expected, &buf, &mut expected);
                    assert_eq!(actual, expected, "seed={seed}, k={k}");
                }
            }
        }
    }
}
