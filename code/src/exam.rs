//! The exam: hide the end of a basket, let a method guess it, and count.

use crate::{best, shop::Order};
use std::thread;

pub const LIST: usize = 20;

/// One question of the exam. `number` is the place of the order in the file.
pub struct Question<'a> {
    pub number: usize,
    pub order: &'a Order,
    pub basket: &'a [usize],
    pub hidden: &'a [usize],
}

/// Hide the last fifth of every basket that has at least five products.
pub fn questions(orders: &[Order], first: usize) -> Vec<Question<'_>> {
    let mut list = Vec::new();
    for (i, order) in orders.iter().enumerate() {
        if order.basket.len() >= 5 {
            let (basket, hidden) = order.basket.split_at(order.basket.len() * 4 / 5);
            list.push(Question { number: first + i, order, basket, hidden });
        }
    }
    list
}

/// Which share of the hidden products is in the list?
pub fn mark(list: &[usize], hidden: &[usize]) -> f32 {
    let found = list.iter().filter(|product| hidden.contains(product)).count();
    found as f32 / hidden.len().min(list.len()) as f32
}

/// Let a method answer all the questions. It gives a score to every product.
pub fn sit(
    questions: &[Question],
    method: impl Fn(&Question) -> Vec<f32> + Sync,
) -> Vec<f32> {
    each(questions, |q| mark(&best::top(&method(q), q.basket, LIST), q.hidden))
}

/// Do the same work for every item of a list, with four helpers at once.
pub fn each<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let work = &work;
    thread::scope(|scope| {
        let parts = items.chunks(items.len().div_ceil(4).max(1));
        let helpers: Vec<_> = parts
            .map(|part| scope.spawn(move || part.iter().map(work).collect::<Vec<R>>()))
            .collect();
        helpers.into_iter().flat_map(|h| h.join().expect("a helper stopped")).collect()
    })
}

/// The average mark, and how far it could be off by luck.
pub fn average(marks: &[f32]) -> (f32, f32) {
    let count = marks.len() as f32;
    let mean = marks.iter().sum::<f32>() / count;
    let spread = marks.iter().map(|m| (m - mean) * (m - mean)).sum::<f32>() / count;
    (100.0 * mean, 200.0 * (spread / count).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks() {
        assert_eq!(mark(&[7, 3, 9, 4], &[3, 5]), 0.5);
        assert_eq!(mark(&[7, 3], &[3, 7, 5, 6]), 1.0);
    }

    #[test]
    fn helpers_keep_the_order() {
        let numbers: Vec<usize> = (0..11).collect();
        assert_eq!(each(&numbers, |n| n * 2), (0..11).map(|n| n * 2).collect::<Vec<_>>());
    }
}
