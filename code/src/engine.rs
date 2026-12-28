//! The whole engine in one small file.

use crate::{
    best,
    clues::{self, CLUES, Facts, Names, Scores, Sold},
    lab::Tables,
    mix::{self, Scale},
    net::{Bend, Net},
    shrink,
};
use std::{fs, io};

const MARK: &[u8; 8] = b"pasand 1";
pub const BITS: u32 = 4;

/// The strongest links of every product: the other product, and the strength in 255ths.
pub struct FewLinks {
    pub each: usize,
    pub list: Vec<(u16, u8)>,
}

impl Scores for FewLinks {
    fn scores(&self, basket: &[usize]) -> Vec<f32> {
        let mut sum = vec![0.0; self.list.len() / self.each];
        for &p in basket {
            for &(other, strength) in &self.list[p * self.each..][..self.each] {
                sum[other as usize] += strength as f32 / 255.0;
            }
        }
        sum
    }
}

/// Taste numbers as small whole numbers, two in each byte, and the size of a step for every product.
pub struct SmallTastes {
    pub count: usize,
    pub steps: Vec<f32>,
    pub pairs: Vec<u8>,
    pub volume: Vec<f32>,
}

impl SmallTastes {
    fn of(&self, p: usize) -> impl Iterator<Item = f32> + '_ {
        let bytes = &self.pairs[p * self.count / 2..][..self.count / 2];
        let number = move |half: u8| (half as f32 - 8.0) * self.steps[p];
        bytes.iter().flat_map(move |byte| [number(byte & 15), number(byte >> 4)])
    }
}

/// Two whole numbers from -7 to 7 in one byte.
pub fn squeeze(numbers: &[f32], step: f32) -> Vec<u8> {
    let half = |x: f32| (shrink::whole(x, step, BITS) + 8.0) as u8;
    numbers.chunks(2).map(|two| half(two[0]) | half(two[1]) << 4).collect()
}

impl Scores for SmallTastes {
    fn scores(&self, basket: &[usize]) -> Vec<f32> {
        let mut middle = vec![0.0; self.count];
        for &p in basket {
            for (m, x) in middle.iter_mut().zip(self.of(p)) {
                *m += self.volume[p] * x;
            }
        }
        let fit = |p: usize| self.of(p).zip(&middle).map(|(x, m)| x * m).sum::<f32>();
        (0..self.steps.len()).map(|p| fit(p) / self.volume[p]).collect()
    }
}

pub struct Engine {
    pub products: Vec<String>,
    pub links: FewLinks,
    pub tastes: SmallTastes,
    pub sold: Vec<Sold>,
    pub scale: Scale,
    pub net: Net,
}

impl Engine {
    pub fn new(
        products: Vec<String>,
        tables: &Tables,
        each: usize,
        sold: Vec<Sold>,
        scale: Scale,
        net: Net,
    ) -> Engine {
        let (mut list, mut steps, mut pairs) = (Vec::new(), Vec::new(), Vec::new());
        for p in 0..products.len() {
            let row = tables.links.row(p);
            for other in best::top(row, &[], each) {
                list.push((other as u16, (row[other] * 255.0).round() as u8));
            }
            let step = shrink::step(tables.tastes.of(p), BITS);
            pairs.extend(squeeze(tables.tastes.of(p), step));
            steps.push(step);
        }
        let volume = tables.tastes.volume.clone();
        let tastes = SmallTastes { count: tables.tastes.count, steps, pairs, volume };
        Engine { products, links: FewLinks { each, list }, tastes, sold, scale, net }
    }

    /// Clues, shortlist, network, best of the list.
    pub fn answer(
        &self,
        basket: &[usize],
        names: &Names,
        sold: &[Sold],
        before: &[(usize, f32, f32)],
        orders: usize,
        how_many: usize,
    ) -> Vec<usize> {
        let (links, tastes) = (&self.links, &self.tastes);
        let rows =
            clues::rows(basket, &Facts { links, tastes, names, sold, before, orders });
        let list = mix::shortlist(&rows, basket);
        let score = |&p: &usize| self.net.score(&self.scale.row(&rows[p]));
        let scores: Vec<f32> = list.iter().map(score).collect();
        best::top(&scores, &[], how_many).into_iter().map(|i| list[i]).collect()
    }

    /// The best products for a basket. `earlier` was bought in one order a month ago.
    pub fn suggest(
        &self,
        basket: &[usize],
        earlier: &[usize],
        how_many: usize,
    ) -> Vec<usize> {
        let names = Names::new(&self.products);
        let before: clues::Before = earlier.iter().map(|&p| (p, 1.0, 30.0)).collect();
        self.answer(basket, &names, &self.sold, &before, before.len().min(1), how_many)
    }

    /// Every part one after the other, and how many bytes each part takes.
    pub fn save(&self, path: &str) -> io::Result<Vec<(&'static str, usize)>> {
        let mut file = MARK.to_vec();
        for size in
            [self.products.len(), self.links.each, self.tastes.count, self.net.bends.len()]
        {
            file.extend((size as u32).to_le_bytes());
        }
        let mut parts = Vec::new();
        let mut from = file.len();
        let mut done = |name, file: &Vec<u8>| {
            parts.push((name, file.len() - from));
            from = file.len();
        };
        for name in &self.products {
            file.extend(name.as_bytes());
            file.push(b'\n');
        }
        done("product names", &file);
        for &(other, strength) in &self.links.list {
            file.extend(other.to_le_bytes());
            file.push(strength);
        }
        done("links", &file);
        self.tastes.steps.iter().for_each(|x| file.extend(x.to_le_bytes()));
        file.extend(&self.tastes.pairs);
        done("taste numbers", &file);
        self.sold.iter().flatten().for_each(|&x| file.extend((x as u16).to_le_bytes()));
        done("sales", &file);
        let mut number = |x: f32| file.extend(x.to_le_bytes());
        self.scale.middle.iter().chain(&self.scale.width).for_each(|&x| number(x));
        self.net.straight.iter().for_each(|&x| number(x));
        for bend in &self.net.bends {
            bend.weights.iter().chain([&bend.begin, &bend.counts]).for_each(|&x| number(x));
        }
        done("the network", &file);
        fs::write(path, file)?;
        Ok(parts)
    }

    pub fn load(path: &str) -> io::Result<Engine> {
        let file = fs::read(path)?;
        let mut rest = Rest(&file);
        if rest.take(8)? != MARK {
            return Err(wrong("this is not an engine"));
        }
        let mut sizes = [0; 4];
        for size in &mut sizes {
            *size = u32::from_le_bytes(rest.array()?) as usize;
        }
        let [count, each, tastes, bends] = sizes;
        if count > 65_536 || each == 0 || each > 1000 || tastes > 1000 || bends > 1000 {
            return Err(wrong("the sizes make no sense"));
        }
        let products = (0..count).map(|_| rest.line()).collect::<io::Result<Vec<_>>>()?;
        let link = |rest: &mut Rest| {
            let other = u16::from_le_bytes(rest.array()?);
            let known = (other as usize) < count;
            if known {
                Ok((other, rest.take(1)?[0]))
            } else {
                Err(wrong("an unknown product"))
            }
        };
        let list =
            (0..count * each).map(|_| link(&mut rest)).collect::<io::Result<Vec<_>>>()?;
        let steps = (0..count).map(|_| rest.number()).collect::<io::Result<Vec<_>>>()?;
        let pairs = rest.take(count * tastes / 2)?.to_vec();
        let mut sold = vec![[0.0; 4]; count];
        for x in sold.iter_mut().flatten() {
            *x = u16::from_le_bytes(rest.array()?) as f32;
        }
        let volume = crate::tastes::volume(&sold.iter().map(|s| s[2]).collect::<Vec<_>>());
        let scale = Scale { middle: rest.clues()?, width: rest.clues()? };
        let straight = rest.clues()?;
        let bends = (0..bends).map(|_| rest.bend()).collect::<io::Result<Vec<_>>>()?;
        Ok(Engine {
            products,
            links: FewLinks { each, list },
            tastes: SmallTastes { count: tastes, steps, pairs, volume },
            sold,
            scale,
            net: Net { straight, bends },
        })
    }
}

fn wrong(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why)
}

/// The part of the file that hasn't been read yet.
struct Rest<'a>(&'a [u8]);

impl<'a> Rest<'a> {
    fn take(&mut self, count: usize) -> io::Result<&'a [u8]> {
        let (taken, rest) =
            self.0.split_at_checked(count).ok_or(wrong("the file is too short"))?;
        self.0 = rest;
        Ok(taken)
    }

    fn array<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        Ok(self.take(N)?.try_into().expect("N bytes"))
    }

    fn number(&mut self) -> io::Result<f32> {
        Ok(f32::from_le_bytes(self.array()?))
    }

    fn clues(&mut self) -> io::Result<[f32; CLUES]> {
        let mut list = [0.0; CLUES];
        for x in &mut list {
            *x = self.number()?;
        }
        Ok(list)
    }

    fn bend(&mut self) -> io::Result<Bend> {
        Ok(Bend { weights: self.clues()?, begin: self.number()?, counts: self.number()? })
    }

    fn line(&mut self) -> io::Result<String> {
        let end =
            self.0.iter().position(|&b| b == b'\n').ok_or(wrong("a name has no end"))?;
        let name = self.take(end)?;
        self.take(1)?;
        String::from_utf8(name.to_vec()).map_err(|_| wrong("a name is not text"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_numbers_in_a_byte() {
        let small = SmallTastes {
            count: 4,
            steps: vec![0.5],
            pairs: squeeze(&[1.0, -3.5, 0.0, 99.0], 0.5),
            volume: vec![1.0],
        };
        assert_eq!(small.of(0).collect::<Vec<_>>(), [1.0, -3.5, 0.0, 3.5]);
    }

    #[test]
    fn a_short_file_is_refused() {
        let path = std::env::temp_dir().join("pasand-short-file");
        fs::write(&path, b"pasand 1\x05\x00\x00\x00").unwrap();
        assert!(Engine::load(path.to_str().unwrap()).is_err());
    }
}
