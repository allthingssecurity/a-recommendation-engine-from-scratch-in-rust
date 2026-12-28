//! The work that several commands share: the two stretches of time, and what is learned from each.

use crate::{
    best,
    clues::{Clues, Names, Sales, by_customer},
    pairs::{self, Links},
    shop::Shop,
    tastes::{self, Tastes},
};

pub struct Lab {
    pub shop: Shop,
    pub sales: Sales,
    pub names: Names,
    pub visits: Vec<Vec<usize>>,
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
        Lab { shop, sales, names, visits }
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
}
