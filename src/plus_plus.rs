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

    let mut min_dists: Vec<f32> = vec![f32::MAX; len];

    // Choose first centroid at random, uniform sampling from input buffer
    centroids.push(buf.get(rng.random_range(0..len)).unwrap().to_owned());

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
