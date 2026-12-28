//! Everything we know about a question, as a few numbers for every product.

use crate::{exam::Question, pairs::Links, shop::Shop, tastes::Tastes};
use std::collections::HashMap;

pub const CLUES: usize = 14;
pub const NAMES: [&str; CLUES] = [
    "links, whole basket",
    "tastes, whole basket",
    "links, last three products",
    "sold in the last 30 days",
    "sold in the last 7 days",
    "sold ever",
    "sold in this season last year",
    "this customer bought it before",
    "how lately they bought it",
    "name like the basket",
    "name like the last product",
    "links, earlier orders",
    "size of the basket",
    "earlier orders of the customer",
];

/// `2009-12-01` as a number of days, so that days can be subtracted.
pub fn day(text: &str) -> usize {
    let part = |from: usize, to: usize| text[from..to].parse::<usize>().expect("a date");
    let (year, month, day) = (part(0, 4), part(5, 7), part(8, 10));
    // count the year from March, so that February with its odd length comes last
    let (year, month) = if month < 3 { (year - 1, month + 9) } else { (year, month - 3) };
    365 * year + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + day
}

/// Anything that can look at a basket and give a score to every product.
pub trait Scores: Sync {
    fn scores(&self, basket: &[usize]) -> Vec<f32>;
}

impl Scores for Links {
    fn scores(&self, basket: &[usize]) -> Vec<f32> {
        self.scores(basket)
    }
}

impl Scores for Tastes {
    fn scores(&self, basket: &[usize]) -> Vec<f32> {
        self.scores(basket)
    }
}

/// Sales of every product up to every day.
pub struct Sales {
    first: usize,
    products: usize,
    until: Vec<f32>,
}

impl Sales {
    pub fn new(shop: &Shop) -> Sales {
        let products = shop.products.len();
        let first = day(&shop.orders[0].day);
        let days = day(&shop.orders[shop.orders.len() - 1].day) - first + 2;
        let mut until = vec![0.0; days * products];
        for order in &shop.orders {
            for &p in &order.basket {
                until[(day(&order.day) - first + 1) * products + p] += 1.0;
            }
        }
        for i in products..until.len() {
            until[i] += until[i - products];
        }
        Sales { first, products, until }
    }

    /// Orders with this product from day `from` until the evening before day `to`.
    pub fn between(&self, product: usize, from: usize, to: usize) -> f32 {
        let last = self.until.len() / self.products - 1;
        let row = |day: usize| day.saturating_sub(self.first).min(last) * self.products;
        self.until[row(to) + product] - self.until[row(from) + product]
    }

    /// Four numbers for every product: the last 30 days, the last 7, ever, and this season last year.
    pub fn on(&self, today: usize) -> Vec<Sold> {
        let sold = |p, from, to| self.between(p, today - from, today - to);
        (0..self.products)
            .map(|p| [sold(p, 30, 0), sold(p, 7, 0), sold(p, today, 0), sold(p, 380, 335)])
            .collect()
    }
}

pub type Sold = [f32; 4];

/// How much two product names have in common. Rare words count more.
pub struct Names {
    words: Vec<Vec<(usize, f32)>>,
    has: Vec<Vec<(usize, f32)>>,
}

impl Names {
    pub fn new(products: &[String]) -> Names {
        let mut number: HashMap<String, usize> = HashMap::new();
        let mut has: Vec<Vec<(usize, f32)>> = Vec::new();
        for (p, name) in products.iter().enumerate() {
            let name = name.to_lowercase();
            let mut list: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).collect();
            list.retain(|word| word.len() > 1);
            list.sort();
            list.dedup();
            for word in list {
                let next = number.len();
                let w = *number.entry(word.to_string()).or_insert(next);
                if w == has.len() {
                    has.push(Vec::new());
                }
                has[w].push((p, 0.0));
            }
        }
        let mut words = vec![Vec::new(); products.len()];
        for (w, list) in has.iter().enumerate() {
            let weight = (products.len() as f32 / list.len() as f32).ln();
            list.iter().for_each(|&(p, _)| words[p].push((w, weight)));
        }
        for list in &mut words {
            let size = list.iter().map(|(_, x)| x * x).sum::<f32>().sqrt();
            list.iter_mut().for_each(|(_, x)| *x /= size);
        }
        has.iter_mut().for_each(Vec::clear);
        for (p, list) in words.iter().enumerate() {
            list.iter().for_each(|&(w, x)| has[w].push((p, x)));
        }
        Names { words, has }
    }

    /// Add the likeness of every product with this one to `scores`: 1 is the same name, 0 no common word.
    pub fn like(&self, product: usize, scores: &mut [f32], share: f32) {
        for &(word, x) in &self.words[product] {
            for &(other, y) in &self.has[word] {
                scores[other] += share * x * y;
            }
        }
    }
}

/// What a customer bought before: product, how many times, days since the last time.
pub type Before = Vec<(usize, f32, f32)>;

/// The numbers of the earlier orders of every customer.
pub fn by_customer(shop: &Shop) -> Vec<Vec<usize>> {
    let mut list = vec![Vec::new(); shop.customers() + 1];
    for (i, order) in shop.orders.iter().enumerate() {
        list[order.customer].push(i);
    }
    list
}

/// Large numbers count less and less: 0, 1, 3, 7 become 0, 0.7, 1.4, 2.1.
pub fn soft(x: f32) -> f32 {
    (1.0 + x.max(0.0)).ln()
}

/// All that is known when a question is asked.
pub struct Facts<'a> {
    pub links: &'a dyn Scores,
    pub tastes: &'a dyn Scores,
    pub names: &'a Names,
    pub sold: &'a [Sold],
    pub before: &'a [(usize, f32, f32)],
    pub orders: usize,
}

/// One row of clues for every product.
pub fn rows(basket: &[usize], facts: &Facts) -> Vec<[f32; CLUES]> {
    let products = facts.sold.len();
    let last = &basket[basket.len().saturating_sub(3)..];
    let bought: Vec<usize> = facts.before.iter().map(|b| b.0).collect();
    let whole = facts.links.scores(basket);
    let tastes = facts.tastes.scores(basket);
    let three = facts.links.scores(last);
    let earlier = facts.links.scores(&bought);
    let (mut like_all, mut like_last) = (vec![0.0; products], vec![0.0; products]);
    for &p in basket {
        facts.names.like(p, &mut like_all, 1.0 / basket.len() as f32);
    }
    if let Some(&p) = basket.last() {
        facts.names.like(p, &mut like_last, 1.0);
    }
    let mut rows = vec![[0.0; CLUES]; products];
    for (p, row) in rows.iter_mut().enumerate() {
        row[0] = soft(20.0 * whole[p]);
        row[1] = soft(20.0 * tastes[p]);
        row[2] = soft(20.0 * three[p]);
        for i in 0..4 {
            row[3 + i] = soft(facts.sold[p][i]);
        }
        row[9] = like_all[p];
        row[10] = like_last[p];
        row[11] = soft(20.0 * earlier[p] / (bought.len() as f32).sqrt().max(1.0));
        row[12] = soft(basket.len() as f32);
        row[13] = soft(facts.orders as f32);
    }
    for &(p, times, ago) in facts.before {
        rows[p][7] = soft(times);
        rows[p][8] = 1.0 / (1.0 + ago / 30.0);
    }
    rows
}

/// Everything that is needed to look up the facts for a question from the list of orders.
pub struct Clues<'a> {
    pub shop: &'a Shop,
    pub links: &'a Links,
    pub tastes: &'a Tastes,
    pub sales: &'a Sales,
    pub names: &'a Names,
    pub visits: &'a [Vec<usize>],
}

impl Clues<'_> {
    /// What this customer bought in earlier orders, and how many orders that were.
    pub fn before(&self, q: &Question) -> (Before, usize) {
        let today = day(&q.order.day) as f32;
        let earlier = self.visits[q.order.customer].iter().take_while(|&&i| i < q.number);
        let (mut list, mut orders) = (HashMap::new(), 0);
        for order in earlier.map(|&i| &self.shop.orders[i]) {
            let ago = today - day(&order.day) as f32;
            for &p in &order.basket {
                let entry = list.entry(p).or_insert((0.0, ago));
                *entry = (entry.0 + 1.0, ago);
            }
            orders += 1;
        }
        let mut list: Before = list.into_iter().map(|(p, (n, ago))| (p, n, ago)).collect();
        list.sort_by_key(|entry| entry.0);
        (list, orders)
    }

    pub fn of(&self, q: &Question) -> Vec<[f32; CLUES]> {
        let (before, orders) = self.before(q);
        let sold = self.sales.on(day(&q.order.day));
        let (links, tastes, names) = (self.links, self.tastes, self.names);
        rows(
            q.basket,
            &Facts { links, tastes, names, sold: &sold, before: &before, orders },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days() {
        assert_eq!(day("2010-01-01") - day("2009-12-01"), 31);
        assert_eq!(day("2012-03-01") - day("2012-02-01"), 29);
        assert_eq!(day("2011-12-09") - day("2009-12-01"), 738);
    }

    #[test]
    fn names() {
        let list = ["Red parasol", "Black parasol", "Cake tin"].map(String::from);
        let mut scores = [0.0; 3];
        Names::new(&list).like(0, &mut scores, 1.0);
        assert!((scores[0] - 1.0).abs() < 1e-5 && scores[1] > 0.0 && scores[2] == 0.0);
    }
}
