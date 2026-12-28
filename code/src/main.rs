mod best;
mod dice;
mod exam;
mod shop;

use shop::Shop;
use std::env;

const HELP: &str = "pasand, a small recommendation engine. Try:
  small                      six baskets from a corner shop
  shop                       the gift shop in numbers
  order 204                  one of its orders
  find \"parasol\"             products with this word in their name
  best 10                    the ten bestsellers
  suggest 5 PRODUCT ...      five suggestions for a basket";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["small"] => small(),
        ["small", "suggest", how_many, ..] => {
            suggest(&Shop::open("data/small"), how_many, &args[3..])
        }
        ["shop"] => numbers(&Shop::open("data")),
        ["order", number] => order(&Shop::open("data"), whole(number)),
        ["find", word] => find(&Shop::open("data"), word),
        ["best", how_many] => bestsellers(&Shop::open("data"), whole(how_many)),
        ["suggest", how_many, ..] => suggest(&Shop::open("data"), how_many, &args[2..]),
        ["question", number] => question(&Shop::open("data"), whole(number)),
        ["rehearse", ..] => test(&Shop::open("data"), 6, &args[1..]),
        ["exam", ..] if !args[1..].contains(&"file") => {
            test(&Shop::open("data"), 8, &args[1..])
        }
        _ => println!("{HELP}"),
    }
}

fn whole(text: &str) -> usize {
    text.parse().unwrap_or_else(|_| panic!("{text} is not a whole number"))
}

/// The small shop as a table: one row for each basket, one column for each product.
fn small() {
    let shop = Shop::open("data/small");
    println!("          {}", shop.products.join("  "));
    for (i, order) in shop.orders.iter().enumerate() {
        let mut row = format!("basket {}  ", i + 1);
        for (product, name) in shop.products.iter().enumerate() {
            let mark = if order.basket.contains(&product) { "x" } else { "." };
            row += &format!("{mark:<width$}", width = name.len() + 2);
        }
        println!("{}", row.trim_end());
    }
}

fn numbers(shop: &Shop) {
    let (orders, products) = (shop.orders.len(), shop.products.len());
    let filled: usize = shop.orders.iter().map(|o| o.basket.len()).sum();
    let mut sizes: Vec<usize> = shop.orders.iter().map(|o| o.basket.len()).collect();
    sizes.sort();
    println!(
        "{:>11}  orders, from {} to {}",
        orders,
        shop.orders[0].day,
        shop.orders[orders - 1].day
    );
    println!("{:>11}  customers", shop.customers());
    println!("{products:>11}  products");
    println!(
        "{:>11}  products in the middle basket, {} in the largest",
        sizes[orders / 2],
        sizes[orders - 1]
    );
    println!("{:>11}  squares in the table", orders * products);
    println!(
        "{filled:>11}  of them filled, {:.2}%",
        100.0 * filled as f64 / (orders * products) as f64
    );
}

fn order(shop: &Shop, number: usize) {
    let order = &shop.orders[number - 1];
    println!("{}, customer {}", order.day, order.customer);
    for &product in &order.basket {
        println!("  {}", shop.products[product]);
    }
}

fn find(shop: &Shop, word: &str) {
    let counts = best::count(&shop.orders, shop.products.len());
    let word = word.to_lowercase();
    for (product, name) in shop.products.iter().enumerate() {
        if name.to_lowercase().contains(&word) {
            println!("{:6} orders  {name}", counts[product]);
        }
    }
}

fn bestsellers(shop: &Shop, how_many: usize) {
    let counts = best::count(&shop.orders, shop.products.len());
    for product in best::top(&counts, &[], how_many) {
        let share = 100.0 * counts[product] / shop.orders.len() as f32;
        println!("{:6} orders {share:5.1}%  {}", counts[product], shop.products[product]);
    }
}

fn numbers_of(shop: &Shop, names: &[&str]) -> Vec<usize> {
    let number = |name: &&str| {
        shop.number(name).unwrap_or_else(|| panic!("no product is called {name}"))
    };
    names.iter().map(number).collect()
}

fn suggest(shop: &Shop, how_many: &str, names: &[&str]) {
    let basket = numbers_of(shop, names);
    let scores = best::count(&shop.orders, shop.products.len());
    for product in best::top(&scores, &basket, whole(how_many)) {
        println!("  {}", shop.products[product]);
    }
}

/// One order, cut into the part that a method may see and the part that it must guess.
fn question(shop: &Shop, number: usize) {
    let questions = exam::questions(&shop.orders[number - 1..number], number - 1);
    let q = questions.first().expect("this order has fewer than five products");
    println!("{}, customer {}", q.order.day, q.order.customer);
    q.basket.iter().for_each(|&p| println!("  {}", shop.products[p]));
    println!("hidden");
    q.hidden.iter().for_each(|&p| println!("  {}", shop.products[p]));
}

/// Learn from the first tenths of the orders, answer questions about the next two tenths.
fn test(shop: &Shop, tenths: usize, method: &[&str]) {
    let (from, to) =
        (shop.orders.len() * tenths / 10, shop.orders.len() * (tenths + 2) / 10);
    let (past, products) = (&shop.orders[..from], shop.products.len());
    let questions = exam::questions(&shop.orders[from..to], from);
    let marks = match method {
        ["random"] => exam::sit(&questions, |q| {
            let mut dice = dice::Dice(q.number as u64 + 1);
            (0..products).map(|_| (dice.roll() >> 40) as f32).collect()
        }),
        ["best"] => {
            let counts = best::count(past, products);
            exam::sit(&questions, |_| counts.clone())
        }
        _ => panic!("no such method"),
    };
    println!(
        "{} learned from {from} orders, {} questions",
        method.join(" "),
        questions.len()
    );
    show("found", &marks);
}

fn show(name: &str, marks: &[f32]) {
    let (mean, error) = exam::average(marks);
    println!("{name:<32} {mean:5.1}%  give or take {error:.1}");
}
