//! A small neural network that corrects the weighted sum.

use crate::{
    clues::CLUES,
    dice::Dice,
    learn::{mistakes, shares, times},
    mix::Short,
};

#[derive(Clone)]
pub struct Net {
    /// The weighted sum of chapter 8.
    pub straight: [f32; CLUES],
    /// For each bend: a weight for every clue, where it begins, and how much it counts.
    pub bends: Vec<Bend>,
}

#[derive(Clone)]
pub struct Bend {
    pub weights: [f32; CLUES],
    pub begin: f32,
    pub counts: f32,
}

impl Bend {
    /// Nothing below zero.
    pub fn open(&self, row: &[f32; CLUES]) -> f32 {
        (times(&self.weights, row) + self.begin).max(0.0)
    }
}

impl Net {
    /// Start from the weighted sum. The bends don't count for anything yet.
    pub fn new(straight: [f32; CLUES], bends: usize, dice: &mut Dice) -> Net {
        let mut bend = |_| Bend {
            weights: std::array::from_fn(|_| 0.5 * dice.small()),
            begin: 0.0,
            counts: 0.0,
        };
        Net { straight, bends: (0..bends).map(&mut bend).collect() }
    }

    pub fn score(&self, row: &[f32; CLUES]) -> f32 {
        let bends: f32 = self.bends.iter().map(|b| b.counts * b.open(row)).sum();
        times(&self.straight, row) + bends
    }

    pub fn correct(&mut self, q: &Short, step: f32) {
        let scores: Vec<f32> = q.rows.iter().map(|row| self.score(row)).collect();
        let mistakes = mistakes(&shares(&scores), &q.wanted);
        let mut change = Net::empty(self.bends.len());
        for (row, mistake) in q.rows.iter().zip(mistakes) {
            for i in 0..CLUES {
                change.straight[i] += mistake * row[i];
            }
            for (bend, c) in self.bends.iter().zip(&mut change.bends) {
                let open = bend.open(row);
                if open > 0.0 {
                    c.counts += mistake * open;
                    let blame = mistake * bend.counts;
                    c.begin += blame;
                    for i in 0..CLUES {
                        c.weights[i] += blame * row[i];
                    }
                }
            }
        }
        self.add(&change, step);
    }

    fn empty(bends: usize) -> Net {
        let bend = Bend { weights: [0.0; CLUES], begin: 0.0, counts: 0.0 };
        Net { straight: [0.0; CLUES], bends: vec![bend; bends] }
    }

    fn add(&mut self, change: &Net, step: f32) {
        for i in 0..CLUES {
            self.straight[i] += step * change.straight[i];
        }
        for (bend, c) in self.bends.iter_mut().zip(&change.bends) {
            bend.counts += step * c.counts;
            bend.begin += step * c.begin;
            for i in 0..CLUES {
                bend.weights[i] += step * c.weights[i];
            }
        }
    }

    pub fn pass(&mut self, questions: &[Short], dice: &mut Dice, step: f32) {
        let mut turn: Vec<usize> = (0..questions.len()).collect();
        dice.shuffle(&mut turn);
        for q in turn.into_iter().map(|i| &questions[i]).filter(|q| !q.wanted.is_empty()) {
            self.correct(q, step);
        }
    }
}
