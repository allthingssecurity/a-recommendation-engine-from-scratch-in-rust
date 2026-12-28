# A Recommendation Engine from Scratch in Rust

The code of the book by Shashank Mohan Jain. The program is called `pasand`. It looks into a shopping basket and suggests what else the customer may want.

It starts with counting bestsellers. Then it counts what is bought together, describes every product with a few numbers (SVD), learns from its mistakes, mixes twelve clues, trains a small neural network, and packs everything into one file of 472 KB. No crates are used, and no graphics card is needed.

## Start

You need [Rust](https://rust-lang.org/tools/install) and git.

    git clone https://github.com/allthingssecurity/a-recommendation-engine-from-scratch-in-rust.git
    cd a-recommendation-engine-from-scratch-in-rust/code
    cargo run -q -- suggest 5 "Edwardian parasol red" "Edwardian parasol natural"

The program was tested on macOS on an Apple M-series Mac. It was not tested on Linux.

The code of each chapter has a tag, from `ch01` to `ch11`. For chapter 3, type `git checkout ch03`.

## What it finds

The program learns from older orders. In newer ones the last fifth of the basket is covered, and it makes 20 suggestions. This is the share of covered products that it finds:

| Method | Found |
|---|---|
| bestsellers | 5.3% |
| bought together | 17.4% |
| 64 numbers for each product (SVD) | 14.9% |
| twelve clues, weighted sum | 30.2% |
| small neural network | 31.8% |
| everything in one file of 472 KB | 31.4% |

These numbers are for one shop and one stretch of time, August to December 2011.

## The data

The orders in `code/data` come from [Online Retail II](https://doi.org/10.24432/C5CG6D) by Daqing Chen, UCI Machine Learning Repository, under the licence [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). They were changed for the book. The notes at the top of the two files say how. The six baskets in `code/data/small` are made up.

The code is under the MIT licence. It is made for learning, not for running a shop.
