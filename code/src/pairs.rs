//! Bought together: one number for every pair of products.

use crate::shop::Order;

pub struct Links {
    pub products: usize,
    pub table: Vec<f32>,
}

/// How often were two products in the same basket?
pub fn count(orders: &[Order], products: usize) -> Links {
    let mut table = vec![0.0; products * products];
    for order in orders {
        for &a in &order.basket {
            for &b in &order.basket {
                table[a * products + b] += 1.0;
            }
        }
    }
    Links { products, table }
}

impl Links {
    pub fn row(&self, product: usize) -> &[f32] {
        &self.table[product * self.products..][..self.products]
    }

    /// Divide by how common the two products are: 1 is always together, 0 is never.
    pub fn fair(mut self) -> Links {
        let n = self.products;
        let sold: Vec<f32> = (0..n).map(|p| self.table[p * n + p]).collect();
        for a in 0..n {
            for b in 0..n {
                let link = &mut self.table[a * n + b];
                *link /= (sold[a] * sold[b]).sqrt().max(1.0);
            }
            self.table[a * n + a] = 0.0;
        }
        self
    }

    /// Add up the rows of all the products in the basket.
    pub fn scores(&self, basket: &[usize]) -> Vec<f32> {
        let mut sum = vec![0.0; self.products];
        for &product in basket {
            for (s, link) in sum.iter_mut().zip(self.row(product)) {
                *s += link;
            }
        }
        sum
    }
}
