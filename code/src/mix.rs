//! One score out of many clues: a weighted sum that learns its weights.

use crate::{
    best,
    clues::{CLUES, Clues},
    dice::Dice,
    exam::{self, Question},
    learn::{mistakes, shares, times},
};

/// A question with a shortlist: the products that stand a chance, and their clues.
pub struct Short {
    pub list: Vec<usize>,
    pub rows: Vec<[f32; CLUES]>,
    /// The places in the shortlist of the products that were hidden.
    pub wanted: Vec<usize>,
    pub hidden: Vec<usize>,
}

/// The best 80 by each of four clues, and all that the customer bought before.
pub fn shortlist(rows: &[[f32; CLUES]], basket: &[usize]) -> Vec<usize> {
    let mut list: Vec<usize> = Vec::new();
    for clue in [0, 2, 3, 9] {
        let scores: Vec<f32> = rows.iter().map(|row| row[clue]).collect();
        list.extend(best::top(&scores, basket, 80));
    }
    list.extend((0..rows.len()).filter(|p| rows[*p][7] > 0.0 && !basket.contains(p)));
    list.sort();
    list.dedup();
    list
}

pub fn short(clues: &Clues, q: &Question) -> Short {
    let all = clues.of(q);
    let list = shortlist(&all, q.basket);
    let rows = list.iter().map(|&p| all[p]).collect();
    let wanted = (0..list.len()).filter(|&i| q.hidden.contains(&list[i])).collect();
    Short { list, rows, wanted, hidden: q.hidden.to_vec() }
}

/// Bring all the clues to the same size: average 0, usual distance from it 1.
#[derive(Clone)]
pub struct Scale {
    pub middle: [f32; CLUES],
    pub width: [f32; CLUES],
}

impl Scale {
    pub fn new(questions: &[Short]) -> Scale {
        let rows = || questions.iter().flat_map(|q| &q.rows);
        let count = rows().count() as f32;
        let (mut middle, mut width) = ([0.0; CLUES], [0.0; CLUES]);
        for i in 0..CLUES {
            middle[i] =
                (rows().map(|row| row[i] as f64).sum::<f64>() / count as f64) as f32;
            let far = rows().map(|row| (row[i] - middle[i]).powi(2) as f64).sum::<f64>();
            width[i] = ((far / count as f64) as f32).sqrt().max(0.001);
        }
        Scale { middle, width }
    }

    pub fn row(&self, row: &[f32; CLUES]) -> [f32; CLUES] {
        std::array::from_fn(|i| (row[i] - self.middle[i]) / self.width[i])
    }

    pub fn all(&self, questions: &mut [Short]) {
        for row in questions.iter_mut().flat_map(|q| &mut q.rows) {
            *row = self.row(row);
        }
    }
}

/// Learn the weights: guess, look at the mistakes, correct.
pub fn learn(questions: &[Short], passes: usize) -> [f32; CLUES] {
    let mut weights = [0.0; CLUES];
    let mut dice = Dice(8);
    let mut turn: Vec<usize> = (0..questions.len()).collect();
    for pass in 0..passes {
        dice.shuffle(&mut turn);
        let step = 0.02 * (1.0 - pass as f32 / passes as f32);
        for q in turn.iter().map(|&i| &questions[i]).filter(|q| !q.wanted.is_empty()) {
            let scores: Vec<f32> = q.rows.iter().map(|row| times(row, &weights)).collect();
            let mistakes = mistakes(&shares(&scores), &q.wanted);
            for (row, mistake) in q.rows.iter().zip(mistakes) {
                for i in 0..CLUES {
                    weights[i] += step * mistake * row[i];
                }
            }
        }
    }
    weights
}

/// The exam for anything that gives a score to a row of clues.
pub fn sit(questions: &[Short], score: impl Fn(&[f32; CLUES]) -> f32 + Sync) -> Vec<f32> {
    exam::each(questions, |q| {
        let scores: Vec<f32> = q.rows.iter().map(&score).collect();
        let best = best::top(&scores, &[], exam::LIST);
        let list: Vec<usize> = best.into_iter().map(|i| q.list[i]).collect();
        exam::mark(&list, &q.hidden)
    })
}
