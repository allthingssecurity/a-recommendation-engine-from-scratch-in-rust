//! The shop: its products and its orders, read from two text files.

use std::fs;

/// One order: the day, the customer, and the products in the basket.
pub struct Order {
    pub day: String,
    pub customer: usize,
    pub basket: Vec<usize>,
}

pub struct Shop {
    pub products: Vec<String>,
    pub orders: Vec<Order>,
}

/// The lines of a file, without the notes that start with `#`.
fn lines(path: &str) -> Vec<String> {
    let text = fs::read_to_string(path).unwrap_or_else(|why| panic!("{path}: {why}"));
    let kept = text.lines().filter(|line| !line.starts_with('#'));
    kept.map(String::from).collect()
}

impl Shop {
    pub fn open(folder: &str) -> Shop {
        let products = lines(&format!("{folder}/products.txt"));
        let orders = lines(&format!("{folder}/orders.txt"));
        let orders = orders.iter().map(|line| read_order(line)).collect();
        Shop { products, orders }
    }

    /// The number of the product with this name.
    pub fn number(&self, name: &str) -> Option<usize> {
        self.products.iter().position(|p| p == name)
    }

    pub fn customers(&self) -> usize {
        self.orders.iter().map(|o| o.customer).max().unwrap_or(0)
    }
}

/// `2009-12-01 1 8 9 10` is a day, a customer, and three products.
fn read_order(line: &str) -> Order {
    let mut words = line.split(' ');
    let day = words.next().expect("a day").to_string();
    let mut numbers = words.map(|w| w.parse().expect("a number"));
    let customer = numbers.next().expect("a customer");
    Order { day, customer, basket: numbers.collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_order_is_read() {
        let order = read_order("2009-12-01 1 8 9 10");
        assert_eq!((order.day.as_str(), order.customer), ("2009-12-01", 1));
        assert_eq!(order.basket, [8, 9, 10]);
    }

    #[test]
    fn every_product_in_an_order_has_a_name() {
        for folder in ["data", "data/small"] {
            let shop = Shop::open(folder);
            let count = shop.products.len();
            assert!(shop.orders.iter().all(|o| o.basket.iter().all(|&p| p < count)));
        }
    }
}
