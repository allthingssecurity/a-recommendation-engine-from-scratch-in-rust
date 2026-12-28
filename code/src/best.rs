//! The first guess: whatever sells best.

use crate::shop::Order;

/// In how many orders is each product?
pub fn count(orders: &[Order], products: usize) -> Vec<f32> {
    let mut counts = vec![0.0; products];
    for order in orders {
        for &product in &order.basket {
            counts[product] += 1.0;
        }
    }
    counts
}

/// The products with the highest scores that aren't in the basket yet.
pub fn top(scores: &[f32], basket: &[usize], how_many: usize) -> Vec<usize> {
    let mut list: Vec<usize> = (0..scores.len()).collect();
    list.retain(|product| !basket.contains(product));
    list.sort_by(|&a, &b| scores[b].total_cmp(&scores[a]));
    list.truncate(how_many);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_basket_is_left_out() {
        assert_eq!(top(&[4.0, 9.0, 7.0, 1.0], &[1], 2), [2, 0]);
    }

    #[test]
    fn small_shop_counts() {
        let shop = crate::shop::Shop::open("data/small");
        assert_eq!(
            count(&shop.orders, shop.products.len()),
            [4.0, 3.0, 2.0, 3.0, 2.0, 1.0]
        );
    }
}
