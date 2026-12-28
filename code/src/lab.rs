//! The work that several commands share: the two stretches of time, and what is learned from each.

use crate::{
    best,
    clues::{Clues, Names, Sales, by_customer},
    exam::{self, Question, questions},
    mix::{self, Scale, Short},
    net::Net,
    pairs::{self, Links},
    shop::Shop,
    shrink,
    tastes::{self, Tastes},
};

pub struct Lab {
    pub shop: Shop,
    pub sales: Sales,
    pub names: Names,
    pub visits: Vec<Vec<usize>>,
    pub keep: usize,
    pub bits: u32,
}

/// The two tables, made from the first orders of the shop.
pub struct Tables {
    pub links: Links,
    pub tastes: Tastes,
}

impl Lab {
    pub fn open() -> Lab {
        let shop = Shop::open("data");
        let (sales, names) = (Sales::new(&shop), Names::new(&shop.products));
        let visits = by_customer(&shop);
        let (keep, bits) = (shop.products.len(), 32);
        Lab { shop, sales, names, visits, keep, bits }
    }

    /// The first tenths of the orders, by number.
    pub fn tenths(&self, tenths: usize) -> usize {
        self.shop.orders.len() * tenths / 10
    }

    pub fn tables(&self, until: usize) -> Tables {
        let (past, products) = (&self.shop.orders[..until], self.shop.products.len());
        let volume = tastes::volume(&best::count(past, products));
        let links = pairs::count(past, products).fair();
        let tastes = tastes::find(past, volume, 64, 12);
        let (links, tastes) =
            (shrink::trim(links, self.keep), shrink::round(tastes, self.bits));
        Tables { links, tastes }
    }

    pub fn clues<'a>(&'a self, tables: &'a Tables) -> Clues<'a> {
        let (links, tastes) = (&tables.links, &tables.tastes);
        Clues {
            shop: &self.shop,
            links,
            tastes,
            sales: &self.sales,
            names: &self.names,
            visits: &self.visits,
        }
    }

    /// The questions from one stretch of time, with tables that only know the orders before it.
    pub fn stretch(&self, from: usize, to: usize) -> Vec<Short> {
        let (from, to) = (self.tenths(from), self.tenths(to));
        let tables = self.tables(from);
        let clues = self.clues(&tables);
        let questions: Vec<Question> = questions(&self.shop.orders[from..to], from);
        exam::each(&questions, |q| mix::short(&clues, q))
    }

    /// Questions to learn from, the questions after them, and the scale that both are brought to.
    pub fn both(&self, tenths: usize) -> (Vec<Short>, Vec<Short>, Scale) {
        let (mut rehearsal, mut exam) =
            (self.stretch(tenths, tenths + 2), self.stretch(tenths + 2, tenths + 4));
        let scale = Scale::new(&rehearsal);
        scale.all(&mut rehearsal);
        scale.all(&mut exam);
        (rehearsal, exam, scale)
    }
}

/// The weighted sum first, then the bends.
pub fn train(rehearsal: &[Short], bends: usize, passes: usize, start: u64) -> Net {
    let mut dice = crate::dice::Dice(77 + start);
    let mut net = Net::new(mix::learn(rehearsal, 16), bends, &mut dice);
    for pass in 0..passes {
        net.pass(rehearsal, &mut dice, 0.02 * (1.0 - pass as f32 / passes as f32));
    }
    net
}
