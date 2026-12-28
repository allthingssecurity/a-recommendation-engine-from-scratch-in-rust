//! A few numbers for every product instead of one number for every pair.

pub struct Tastes {
    pub count: usize,
    /// `count` numbers for each product, one product after the other.
    pub numbers: Vec<f32>,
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
                *s += x;
            }
        }
        sum
    }

    /// Multiply back: a product scores high if its numbers fit those of the basket.
    pub fn scores(&self, basket: &[usize]) -> Vec<f32> {
        let basket = self.basket(basket);
        let fit =
            |p: usize| self.of(p).iter().zip(&basket).map(|(x, y)| x * y).sum::<f32>();
        (0..self.numbers.len() / self.count).map(fit).collect()
    }
}
