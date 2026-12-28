//! Make the tables small: fewer links, fewer bits.

use crate::{best, pairs::Links, tastes::Tastes};

/// Keep only the strongest links of every product.
pub fn trim(mut links: Links, keep: usize) -> Links {
    if keep >= links.products {
        return links;
    }
    for p in 0..links.products {
        let strongest = best::top(links.row(p), &[], keep);
        let row = &mut links.table[p * links.products..][..links.products];
        let kept: Vec<f32> = strongest.iter().map(|&other| row[other]).collect();
        row.fill(0.0);
        for (&other, link) in strongest.iter().zip(kept) {
            row[other] = link;
        }
    }
    links
}

/// The largest whole number that fits: 7 for 4 bits, 1 for 2 bits.
pub fn largest(bits: u32) -> f32 {
    ((1 << (bits - 1)) - 1) as f32
}

/// The best size of one step for a few numbers, tried from small to large.
pub fn step(numbers: &[f32], bits: u32) -> f32 {
    let longest = numbers.iter().fold(0.0, |far: f32, x| far.max(x.abs())).max(1e-9);
    let mut best = (f32::MAX, longest);
    for i in 4..=20 {
        let step = longest * i as f32 / 20.0 / largest(bits);
        let error = |x: &f32| (x - whole(*x, step, bits) * step).powi(2);
        let sum: f32 = numbers.iter().map(error).sum();
        if sum < best.0 {
            best = (sum, step);
        }
    }
    best.1
}

/// The nearest whole number of steps.
pub fn whole(x: f32, step: f32, bits: u32) -> f32 {
    (x / step).round().clamp(-largest(bits), largest(bits))
}

/// Round the taste numbers of every product. With 0 bits nothing is left of them.
pub fn round(mut tastes: Tastes, bits: u32) -> Tastes {
    if bits == 0 {
        tastes.numbers.fill(0.0);
    } else if bits < 32 {
        for numbers in tastes.numbers.chunks_mut(tastes.count) {
            let step = step(numbers, bits);
            numbers.iter_mut().for_each(|x| *x = whole(*x, step, bits) * step);
        }
    }
    tastes
}

/// Bytes for both tables. A link needs two bytes for the product and one for its strength.
pub fn bytes(products: usize, tastes: usize, keep: usize, bits: u32) -> usize {
    let links = if keep < products { products * keep * 3 } else { products * products * 4 };
    links + products * tastes * bits as usize / 8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding() {
        assert_eq!(whole(0.33, 0.1, 4), 3.0);
        assert_eq!(whole(-9.0, 0.1, 4), -7.0);
    }

    #[test]
    fn only_the_strongest_links_stay() {
        let links = Links { products: 3, table: vec![0., 5., 2., 5., 0., 1., 2., 1., 0.] };
        assert_eq!(trim(links, 1).table, [0., 5., 0., 5., 0., 0., 2., 0., 0.]);
    }
}
