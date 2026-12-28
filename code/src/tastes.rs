//! A few numbers for every product instead of one number for every pair.

use crate::{dice::Dice, shop::Order};

pub struct Tastes {
    pub count: usize,
    /// `count` numbers for each product, one product after the other.
    pub numbers: Vec<f32>,
    /// How loud each product may speak.
    pub volume: Vec<f32>,
}

/// One round: products -> baskets -> products.
pub fn round(orders: &[Order], volume: &[f32], numbers: &[f32]) -> Vec<f32> {
    let mut next = vec![0.0; numbers.len()];
    for order in orders {
        let basket: f32 = order.basket.iter().map(|&p| volume[p] * numbers[p]).sum();
        for &p in &order.basket {
            next[p] += volume[p] * basket;
        }
    }
    next
}

/// Make the squares of the numbers add up to 1.
pub fn resize(numbers: &mut [f32]) {
    let size = numbers.iter().map(|x| x * x).sum::<f32>().sqrt();
    numbers.iter_mut().for_each(|x| *x /= size);
}

/// Take away what an earlier taste already says.
fn remove(numbers: &mut [f32], earlier: &[f32]) {
    let same: f32 = numbers.iter().zip(earlier).map(|(x, y)| x * y).sum();
    for (x, y) in numbers.iter_mut().zip(earlier) {
        *x -= same * y;
    }
}

/// Find the tastes one after the other.
pub fn find(orders: &[Order], volume: Vec<f32>, count: usize, rounds: usize) -> Tastes {
    let products = volume.len();
    let mut dice = Dice(2026);
    let mut found: Vec<Vec<f32>> = Vec::new();
    for _ in 0..count {
        let mut numbers: Vec<f32> = (0..products).map(|_| dice.small()).collect();
        for _ in 0..rounds {
            numbers = round(orders, &volume, &numbers);
            for earlier in &found {
                remove(&mut numbers, earlier);
            }
            resize(&mut numbers);
        }
        if numbers.iter().sum::<f32>() < 0.0 {
            numbers.iter_mut().for_each(|x| *x = -*x);
        }
        found.push(numbers);
    }
    let numbers =
        (0..products).flat_map(|p| found.iter().map(move |taste| taste[p])).collect();
    Tastes { count, numbers, volume }
}

/// Products in many orders speak more softly. In 16 times as many: half as loud.
pub fn volume(sold: &[f32]) -> Vec<f32> {
    sold.iter().map(|s| s.max(1.0).powf(-0.25)).collect()
}

impl Tastes {
    pub fn of(&self, product: usize) -> &[f32] {
        &self.numbers[product * self.count..][..self.count]
    }

    /// The taste numbers of a basket: those of its products, added up.
    pub fn basket(&self, basket: &[usize]) -> Vec<f32> {
        let mut sum = vec![0.0; self.count];
        for &p in basket {
            for (s, x) in sum.iter_mut().zip(self.of(p)) {
                *s += self.volume[p] * x;
            }
        }
        sum
    }

    /// Multiply back: a product scores high if its numbers fit those of the basket.
    pub fn scores(&self, basket: &[usize]) -> Vec<f32> {
        let basket = self.basket(basket);
        let fit =
            |p: usize| self.of(p).iter().zip(&basket).map(|(x, y)| x * y).sum::<f32>();
        (0..self.volume.len()).map(|p| fit(p) / self.volume[p]).collect()
    }
}
