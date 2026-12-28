//! Taste numbers learned from mistakes, one small correction at a time.

use crate::{best, dice::Dice, shop::Order};

pub struct Learned {
    pub count: usize,
    /// The numbers of a product when it is in the basket.
    pub asks: Vec<f32>,
    /// The numbers of a product when it could be the answer.
    pub answers: Vec<f32>,
    /// A head start for products that sell well.
    pub start: Vec<f32>,
}

/// Turn scores into shares that add up to 1. One point more makes a share 2.7 times as large.
pub fn shares(scores: &[f32]) -> Vec<f32> {
    let best = scores.iter().copied().fold(f32::MIN, f32::max);
    let sizes: Vec<f32> = scores.iter().map(|s| (s - best).exp()).collect();
    let total: f32 = sizes.iter().sum();
    sizes.iter().map(|size| size / total).collect()
}

/// What should have come out, minus what came out.
pub fn mistakes(shares: &[f32], wanted: &[usize]) -> Vec<f32> {
    let mut list: Vec<f32> = shares.iter().map(|share| -share).collect();
    for &product in wanted {
        list[product] += 1.0 / wanted.len() as f32;
    }
    list
}

pub fn times(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Move `numbers` a little way along `direction`.
fn nudge(numbers: &mut [f32], direction: &[f32], step: f32) {
    for (x, d) in numbers.iter_mut().zip(direction) {
        *x += step * d;
    }
}

impl Learned {
    /// Begin with small random numbers.
    pub fn new(orders: &[Order], products: usize, count: usize) -> Learned {
        let mut dice = Dice(5);
        let mut some = || (0..products * count).map(|_| 0.1 * dice.small()).collect();
        let (asks, answers) = (some(), some());
        let sold = best::count(orders, products);
        let start = sold.iter().map(|s| (s.max(0.5) / 1000.0).ln()).collect();
        Learned { count, asks, answers, start }
    }

    fn basket(&self, basket: &[usize]) -> Vec<f32> {
        let mut sum = vec![0.0; self.count];
        for &p in basket {
            nudge(
                &mut sum,
                &self.asks[p * self.count..],
                1.0 / (basket.len() as f32).sqrt(),
            );
        }
        sum
    }

    pub fn scores(&self, basket: &[usize]) -> Vec<f32> {
        let middle = self.basket(basket);
        let answers = self.answers.chunks_exact(self.count);
        answers
            .zip(&self.start)
            .map(|(answer, start)| start + times(answer, &middle))
            .collect()
    }

    /// One order: guess the hidden part, look at the mistakes, correct the numbers.
    pub fn correct(&mut self, basket: &[usize], hidden: &[usize], step: f32) {
        let middle = self.basket(basket);
        let mut scores = self.scores(basket);
        for &p in basket {
            scores[p] = f32::MIN;
        }
        let mistakes = mistakes(&shares(&scores), hidden);
        let mut push = vec![0.0; self.count];
        for (p, &mistake) in mistakes.iter().enumerate() {
            let answer = &mut self.answers[p * self.count..][..self.count];
            nudge(&mut push, answer, mistake);
            nudge(answer, &middle, step * mistake);
        }
        let step = step / (basket.len() as f32).sqrt();
        for &p in basket {
            nudge(&mut self.asks[p * self.count..][..self.count], &push, step);
        }
    }

    /// Go through all the orders once, each time hiding other products.
    pub fn pass(&mut self, orders: &[Order], dice: &mut Dice, step: f32) {
        let mut turn: Vec<usize> = (0..orders.len()).collect();
        dice.shuffle(&mut turn);
        for i in turn {
            let mut basket = orders[i].basket.clone();
            if basket.len() > 1 {
                dice.shuffle(&mut basket);
                let (shown, hidden) = basket.split_at((basket.len() * 4 / 5).max(1));
                self.correct(shown, hidden, step);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_correction_helps() {
        let orders = crate::shop::Shop::open("data/small").orders;
        let mut learned = Learned::new(&orders, 6, 2);
        let before = shares(&learned.scores(&[4]))[3];
        learned.correct(&[4], &[3], 0.3);
        assert!(shares(&learned.scores(&[4]))[3] > before);
    }
}
