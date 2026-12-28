mod best;
mod clues;
mod dice;
mod engine;
mod exam;
mod lab;
mod learn;
mod mix;
mod net;
mod pairs;
mod shop;
mod shrink;
mod tastes;

use shop::Shop;
use std::env;
use std::{cmp::Reverse, collections::BTreeMap};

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
        ["small", "pairs"] => small_pairs(false),
        ["small", "fair"] => small_pairs(true),
        ["links", kind, product] => links(&Shop::open("data"), kind, product),
        ["small", "tastes"] => small_tastes(),
        ["small", "rounds"] => small_rounds(),
        ["small", "svd"] => small_svd(),
        ["taste", number] => taste(&Shop::open("data"), whole(number)),
        ["near", product] => near(&Shop::open("data"), product),
        ["fits", how_many, ..] => fits(&Shop::open("data"), whole(how_many), &args[2..]),
        ["small", "learn"] => small_learn(),
        ["learn", count] => learn_all(&Shop::open("data"), whole(count)),
        ["clues", number, product] => clues_of(whole(number), product),
        ["clues"] => all_clues(),
        ["season", product] => season(&Shop::open("data"), product),
        ["mix"] => mix(),
        ["mix", "without", ..] => without(&args[2..]),
        ["compare", number] => compare(whole(number)),
        ["net", bends] => net(whole(bends)),
        ["bends"] => bends(),
        ["shrink", keep, bits] => shrink_to(whole(keep), whole(bits) as u32),
        ["round", product, bits] => {
            rounded(&Shop::open("data"), product, whole(bits) as u32)
        }
        ["pack", path, tenths] => pack(path, whole(tenths)),
        ["ask", path, how_many, ..] => ask(path, whole(how_many), &args[3..]),
        ["exam", "file", path] => exam_file(path),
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
    let scores = pairs::count(&shop.orders, shop.products.len()).fair().scores(&basket);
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
        ["pairs"] => {
            let links = pairs::count(past, products);
            exam::sit(&questions, |q| links.scores(q.basket))
        }
        ["fair"] => {
            let links = pairs::count(past, products).fair();
            exam::sit(&questions, |q| links.scores(q.basket))
        }
        ["peek"] => {
            let links = pairs::count(&shop.orders[..to], products).fair();
            exam::sit(&questions, |q| links.scores(q.basket))
        }
        ["words", count] => {
            let words = words(shop, whole(count));
            exam::sit(&questions, |q| words.scores(q.basket))
        }
        ["tastes", count] => {
            let volume = tastes::volume(&best::count(past, products));
            let tastes = tastes::find(past, volume, whole(count), 12);
            exam::sit(&questions, |q| tastes.scores(q.basket))
        }
        ["loud", count] => {
            let tastes = tastes::find(past, vec![1.0; products], whole(count), 12);
            exam::sit(&questions, |q| tastes.scores(q.basket))
        }
        ["learned", count] => {
            let mut learned = learn::Learned::new(past, products, whole(count));
            let mut dice = dice::Dice(5);
            for pass in 0..12 {
                learned.pass(past, &mut dice, 0.3 * (1.0 - pass as f32 / 12.0));
            }
            exam::sit(&questions, |q| learned.scores(q.basket))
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

/// One line of a table: a name, then every cell in a column of its own.
fn line(name: &str, cells: impl Iterator<Item = String>) {
    println!("{name:<10}{}", cells.map(|cell| format!("{cell:>10}")).collect::<String>());
}

fn heading(shop: &Shop) {
    line("", shop.products.iter().cloned());
}

fn print_table(shop: &Shop, links: &pairs::Links, digits: usize) {
    heading(shop);
    for (p, name) in shop.products.iter().enumerate() {
        line(name, links.row(p).iter().map(|link| format!("{link:.digits$}")));
    }
}

fn small_pairs(fair: bool) {
    let shop = Shop::open("data/small");
    let links = pairs::count(&shop.orders, shop.products.len());
    if fair { print_table(&shop, &links.fair(), 2) } else { print_table(&shop, &links, 0) }
}

/// The five strongest links of a product.
fn links(shop: &Shop, kind: &str, product: &str) {
    let p = numbers_of(shop, &[product])[0];
    let mut links = pairs::count(&shop.orders, shop.products.len());
    if kind == "fair" {
        links = links.fair();
    }
    let digits = if kind == "count" { 0 } else { 2 };
    for other in best::top(links.row(p), &[p], 5) {
        println!("  {:6.digits$}  {}", links.row(p)[other], shop.products[other]);
    }
}

/// Print the table that comes out when the two small tables are multiplied back.
fn multiplied(shop: &Shop, tastes: &tastes::Tastes) {
    heading(shop);
    let mut off = 0.0;
    for (i, order) in shop.orders.iter().enumerate() {
        let scores = tastes.scores(&order.basket);
        for (p, score) in scores.iter().enumerate() {
            let mark = if order.basket.contains(&p) { 1.0 } else { 0.0 };
            off += (score - mark) * (score - mark);
        }
        line(
            &format!("basket {}", i + 1),
            scores.iter().map(|score| format!("{score:.2}")),
        );
    }
    println!("all the misses squared and added up: {off:.2}");
}

/// Taste numbers that a person made up: one for breakfast, one for tea time.
fn small_tastes() {
    let shop = Shop::open("data/small");
    let numbers = vec![0.7, 0.0, 0.6, 0.0, 0.4, 0.0, 0.0, 0.7, 0.0, 0.6, 0.0, 0.4];
    multiplied(&shop, &tastes::Tastes { count: 2, numbers, volume: vec![1.0; 6] });
}

/// One taste for each of the most common words: 1 if the word is in the name, 0 if not.
fn words(shop: &Shop, count: usize) -> tastes::Tastes {
    let names: Vec<String> = shop.products.iter().map(|name| name.to_lowercase()).collect();
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for word in names.iter().flat_map(|name| name.split(' ')).filter(|word| word.len() > 2)
    {
        *seen.entry(word).or_insert(0) += 1;
    }
    let mut list: Vec<(&str, usize)> = seen.into_iter().collect();
    list.sort_by_key(|entry| Reverse(entry.1));
    let has = |name: &str, word: &str| name.split(' ').any(|w| w == word) as u8 as f32;
    let row =
        |name: &String| list[..count].iter().map(|w| has(name, w.0)).collect::<Vec<f32>>();
    let numbers = names.iter().flat_map(row).collect();
    tastes::Tastes { count, numbers, volume: vec![1.0; names.len()] }
}

fn small_rounds() {
    let shop = Shop::open("data/small");
    let mut numbers = vec![1.0; 6];
    heading(&shop);
    for i in 0..=8 {
        line(&format!("round {i}"), numbers.iter().map(|x| format!("{x:.2}")));
        numbers = tastes::round(&shop.orders, &[1.0; 6], &numbers);
        tastes::resize(&mut numbers);
    }
}

fn small_svd() {
    let shop = Shop::open("data/small");
    let tastes = tastes::find(&shop.orders, vec![1.0; 6], 2, 60);
    for (p, name) in shop.products.iter().enumerate() {
        println!("{name:<10}{:5.2} {:5.2}", tastes.of(p)[0], tastes.of(p)[1]);
    }
    println!();
    multiplied(&shop, &tastes);
}

fn all_tastes(shop: &Shop) -> tastes::Tastes {
    let volume = tastes::volume(&best::count(&shop.orders, shop.products.len()));
    tastes::find(&shop.orders, volume, 64, 12)
}

/// The two ends of one taste.
fn taste(shop: &Shop, number: usize) {
    let tastes = all_tastes(shop);
    let up: Vec<f32> = (0..shop.products.len()).map(|p| tastes.of(p)[number - 1]).collect();
    let down: Vec<f32> = up.iter().map(|x| -x).collect();
    for (name, end) in [("one end", &up), ("the other end", &down)] {
        println!("{name}");
        for p in best::top(end, &[], 6) {
            println!("  {:5.2}  {}", up[p], shop.products[p]);
        }
    }
}

/// Suggestions from the taste numbers.
fn fits(shop: &Shop, how_many: usize, names: &[&str]) {
    let basket = numbers_of(shop, names);
    for product in best::top(&all_tastes(shop).scores(&basket), &basket, how_many) {
        println!("  {}", shop.products[product]);
    }
}

/// The products whose taste numbers point the same way.
fn near(shop: &Shop, product: &str) {
    let (tastes, p) = (all_tastes(shop), numbers_of(shop, &[product])[0]);
    let size = |a: usize| tastes.of(a).iter().map(|x| x * x).sum::<f32>().sqrt();
    let same =
        |a: usize| tastes.of(a).iter().zip(tastes.of(p)).map(|(x, y)| x * y).sum::<f32>();
    let counts = best::count(&shop.orders, shop.products.len());
    let like =
        |a: usize| if counts[a] < 50.0 { 0.0 } else { same(a) / (size(a) * size(p)) };
    let likes: Vec<f32> = (0..shop.products.len()).map(like).collect();
    for other in best::top(&likes, &[p], 5) {
        println!("  {:.2}  {}", likes[other], shop.products[other]);
    }
}

/// What goes with tea? The shares after more and more passes.
fn small_learn() {
    let shop = Shop::open("data/small");
    let mut learned = learn::Learned::new(&shop.orders, 6, 2);
    let mut dice = dice::Dice(1);
    heading(&shop);
    for pass in 0..=200 {
        if [0, 1, 5, 20, 50, 200].contains(&pass) {
            let mut scores = learned.scores(&[4]);
            scores[4] = f32::MIN;
            let shares = learn::shares(&scores);
            line(&format!("pass {pass}"), shares.iter().map(|share| format!("{share:.2}")));
        }
        learned.pass(&shop.orders, &mut dice, 0.3);
    }
}

/// The rehearsal after every second pass.
fn learn_all(shop: &Shop, count: usize) {
    let (from, to) = (shop.orders.len() * 6 / 10, shop.orders.len() * 8 / 10);
    let (past, questions) =
        (&shop.orders[..from], exam::questions(&shop.orders[from..to], from));
    let mut learned = learn::Learned::new(past, shop.products.len(), count);
    let mut dice = dice::Dice(5);
    for pass in 0..=12 {
        if pass < 2 || pass % 2 == 0 {
            show(
                &format!("after pass {pass}"),
                &exam::sit(&questions, |q| learned.scores(q.basket)),
            );
        }
        if pass < 12 {
            learned.pass(past, &mut dice, 0.3 * (1.0 - pass as f32 / 12.0));
        }
    }
}

/// All the clues about one product, for the question made from one order.
fn clues_of(number: usize, product: &str) {
    let lab = lab::Lab::open();
    let p = numbers_of(&lab.shop, &[product])[0];
    let tables = lab.tables(lab.tenths(8));
    let q = &exam::questions(&lab.shop.orders[number - 1..number], number - 1)[0];
    let rows = lab.clues(&tables).of(q);
    for (i, name) in clues::NAMES.iter().enumerate() {
        println!("{name:<32} {:5.2}", rows[p][i]);
    }
}

/// How far does each clue get alone?
fn all_clues() {
    let lab = lab::Lab::open();
    let from = lab.tenths(6);
    let tables = lab.tables(from);
    let clues = lab.clues(&tables);
    let questions = exam::questions(&lab.shop.orders[from..lab.tenths(8)], from);
    for (i, name) in clues::NAMES.iter().enumerate().take(12) {
        show(
            name,
            &exam::sit(&questions, |q| clues.of(q).iter().map(|row| row[i]).collect()),
        );
    }
}

/// Orders of one product in every month.
fn season(shop: &Shop, product: &str) {
    let p = numbers_of(shop, &[product])[0];
    let mut months: Vec<(&str, usize)> = Vec::new();
    for order in &shop.orders {
        let month = &order.day[..7];
        if months.last().is_none_or(|last| last.0 != month) {
            months.push((month, 0));
        }
        if order.basket.contains(&p) {
            months.last_mut().expect("a month").1 += 1;
        }
    }
    for (month, count) in months {
        println!("{}", format!("{month} {count:4} {}", "*".repeat(count / 5)).trim_end());
    }
}

fn mix() {
    let (rehearsal, exam, _) = lab::Lab::open().both(6);
    let hidden: usize = exam.iter().map(|q| q.hidden.len()).sum();
    let wanted: usize = exam.iter().map(|q| q.wanted.len()).sum();
    let length: usize = exam.iter().map(|q| q.list.len()).sum();
    println!("{} questions to learn from, {} in the exam", rehearsal.len(), exam.len());
    println!(
        "{} products on a shortlist, {:.0}% of the hidden ones are on it",
        length / exam.len(),
        100.0 * wanted as f32 / hidden as f32
    );
    let weights = mix::learn(&rehearsal, 16);
    for (name, weight) in clues::NAMES.iter().zip(weights).take(12) {
        println!("  {weight:5.2}  {name}");
    }
    show("weighted sum", &mix::sit(&exam, |row| learn::times(row, &weights)));
}

/// Learn again with some clues taken out, by their numbers.
fn without(numbers: &[&str]) {
    let (mut rehearsal, mut exam, _) = lab::Lab::open().both(6);
    for number in numbers {
        for row in rehearsal.iter_mut().chain(&mut exam).flat_map(|q| &mut q.rows) {
            row[whole(number) - 1] = 0.0;
        }
    }
    let weights = mix::learn(&rehearsal, 16);
    let name = match numbers {
        [] => "all the clues".to_string(),
        _ => format!("without {}", numbers.join(" ")),
    };
    show(&name, &mix::sit(&exam, |row| learn::times(row, &weights)));
}

/// The first eight guesses for one exam question: links alone, and all the clues together.
fn compare(number: usize) {
    let lab = lab::Lab::open();
    let (rehearsal, _, scale) = lab.both(6);
    let weights = mix::learn(&rehearsal, 16);
    let tables = lab.tables(lab.tenths(8));
    let q = &exam::questions(&lab.shop.orders[number - 1..number], number - 1)[0];
    let short = mix::short(&lab.clues(&tables), q);
    let scores: Vec<f32> =
        short.rows.iter().map(|row| learn::times(&scale.row(row), &weights)).collect();
    let mixed = best::top(&scores, &[], 8).into_iter().map(|i| short.list[i]).collect();
    let alone = best::top(&tables.links.scores(q.basket), q.basket, 8);
    for (name, list) in [("links alone", alone), ("all the clues", mixed)] {
        println!("{name}");
        for p in list {
            let mark = if q.hidden.contains(&p) { "*" } else { " " };
            println!("{mark} {}", lab.shop.products[p]);
        }
    }
}

/// The weighted sum against three networks that start from different dice.
fn race(lab: &lab::Lab, tenths: usize, bends: usize) {
    let (rehearsal, exam, _) = lab.both(tenths);
    let weights = mix::learn(&rehearsal, 16);
    let sum = mix::sit(&exam, |row| learn::times(row, &weights));
    show("weighted sum", &sum);
    let nets = exam::each(&[1, 2, 3], |&start| lab::train(&rehearsal, bends, 20, start));
    for (i, net) in nets.iter().enumerate() {
        let marks = mix::sit(&exam, |row| net.score(row));
        show(&format!("network {}", i + 1), &marks);
        let ahead: Vec<f32> = marks.iter().zip(&sum).map(|(net, sum)| net - sum).collect();
        show("  ahead of the sum by", &ahead);
    }
}

fn net(bends: usize) {
    race(&lab::Lab::open(), 6, bends);
}

/// How many bends? Learn from the stretch before the rehearsal, try it on the rehearsal.
fn bends() {
    let (learn, check, _) = lab::Lab::open().both(4);
    let weights = mix::learn(&learn, 16);
    show("weighted sum", &mix::sit(&check, |row| learn::times(row, &weights)));
    let sizes = [2, 4, 8, 16, 32];
    let nets = exam::each(&sizes, |&bends| lab::train(&learn, bends, 20, 1));
    for (bends, net) in sizes.iter().zip(nets) {
        show(&format!("{bends} bends"), &mix::sit(&check, |row| net.score(row)));
    }
}

/// Cut the tables down, learn everything again, and rehearse.
fn shrink_to(keep: usize, bits: u32) {
    let mut lab = lab::Lab::open();
    let products = lab.shop.products.len();
    (lab.keep, lab.bits) = (keep.min(products), bits);
    let kilobytes = shrink::bytes(products, 64, lab.keep, bits) as f64 / 1000.0;
    println!("{} links for each product, {bits} bits: {kilobytes:.0} KB", lab.keep);
    race(&lab, 4, 16);
}

/// The first eight taste numbers of a product, before and after rounding.
fn rounded(shop: &Shop, product: &str, bits: u32) {
    let (tastes, p) = (all_tastes(shop), numbers_of(shop, &[product])[0]);
    let step = shrink::step(tastes.of(p), bits);
    println!("one step is {step:.4}");
    for &x in &tastes.of(p)[..8] {
        let whole = shrink::whole(x, step, bits) + 0.0;
        println!("{x:8.4}  {whole:3} steps  {:8.4}", whole * step);
    }
}

/// Learn from the first tenths of the orders and write the engine to a file.
fn pack(path: &str, tenths: usize) {
    let mut lab = lab::Lab::open();
    (lab.keep, lab.bits) = (10, engine::BITS);
    let mut questions = lab.stretch(tenths - 2, tenths);
    let scale = mix::Scale::new(&questions);
    scale.all(&mut questions);
    let net = lab::train(&questions, 16, 20, 1);
    let until = lab.tenths(tenths);
    let tables = lab.tables(until);
    let today = clues::day(&lab.shop.orders[until - 1].day) + 1;
    let sold = lab.sales.on(today);
    let engine =
        engine::Engine::new(lab.shop.products, &tables, lab.keep, sold, scale, net);
    let parts = engine.save(path).unwrap_or_else(|why| panic!("{path}: {why}"));
    for (name, bytes) in &parts {
        println!("{bytes:8} bytes  {name}");
    }
    println!("{:8} bytes in all", parts.iter().map(|part| part.1).sum::<usize>() + 24);
}

/// Suggestions from the file alone. Products after the word `before` were bought in earlier orders.
fn ask(path: &str, how_many: usize, names: &[&str]) {
    let engine = engine::Engine::load(path).unwrap_or_else(|why| panic!("{path}: {why}"));
    let number = |name: &&str| {
        let place = engine.products.iter().position(|p| p == name);
        place.unwrap_or_else(|| panic!("no product is called {name}"))
    };
    let cut = names.iter().position(|&name| name == "before").unwrap_or(names.len());
    let basket: Vec<usize> = names[..cut].iter().map(number).collect();
    let before: Vec<usize> = names[cut..].iter().skip(1).map(number).collect();
    for p in engine.suggest(&basket, &before, how_many) {
        println!("  {}", engine.products[p]);
    }
}

/// The exam with nothing but the file and the diary of the shop.
fn exam_file(path: &str) {
    let engine = engine::Engine::load(path).unwrap_or_else(|why| panic!("{path}: {why}"));
    let lab = lab::Lab::open();
    let from = lab.tenths(8);
    let questions = exam::questions(&lab.shop.orders[from..], from);
    let tables = lab.tables(1);
    let diary = lab.clues(&tables);
    for fresh in [true, false] {
        let marks = exam::each(&questions, |q| {
            let (before, orders) = diary.before(q);
            let today = lab.sales.on(clues::day(&q.order.day));
            let sold = if fresh { &today } else { &engine.sold };
            exam::mark(
                &engine.answer(q.basket, &lab.names, sold, &before, orders, exam::LIST),
                q.hidden,
            )
        });
        show(
            if fresh {
                "sales brought in every morning"
            } else {
                "sales as they are in the file"
            },
            &marks,
        );
    }
}
