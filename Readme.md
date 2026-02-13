# Data Structures & Algorithms in Rust 

![Rust](https://img.shields.io/badge/Language-Rust-orange.svg) ![Build Status](https://img.shields.io/badge/build-passing-brightgreen.svg) ![License](https://img.shields.io/badge/license-MIT-blue.svg)

## About The Project

This is a personal journey into implementing classic **Data Structures and Algorithms (DSA)** using idiomatic Rust.

While resources for DSA in languages like **C++** (STL) and **Python** are abundant, finding high quality, ground up implementations in **Rust** can be challenging. Rust's strict memory safety, ownership model, and borrow checker make implementing even "simple" algorithms like Linked Lists or Quick Sort a unique challenge compared to other languages.

This repository serves as both a learning resource and a reference for writing memory-safe, efficient, and idiomatic Rust code.

## Implementations

### 1. Sorting Algorithms (`core/sortings`)

A deep dive into $O(N^2)$ and $O(N \log N)$ sorting algorithms, focusing on idiomatic Rust and memory efficiency.

* **[Bubble Sort](core/sortings/src/bubble_sort.rs)** - The naive implementation.
* **[Optimized Bubble Sort](core/sortings/src/bubble_sort_optimized.rs)** - Adds a flag to detect early completion.
* **[Bidirectional Bubble Sort](core/sortings/src/bidirectional_bubble_sort.rs)** - Bidirectional variation.
* **[Shifting Bounds Sort](core/sortings/src/bidirectional_bubble_sort_shifting.rs)** - Dynamically shrinks the sorting window based on the last swap.
* **[Selection Sort](core/sortings/src/selection_sort.rs)** - Minimizes writes by finding the minimum element first.
* **[Insertion Sort](core/sortings/src/insertion_sort.rs)** - Efficient for small or partially sorted datasets; handles `usize` underflow carefully.
* **[Merge Sort](core/sortings/src/merge_sort.rs)** - Memory-efficient implementation using a single scratch buffer.
* **[Quick Sort](core/sortings/src/quick_sort.rs)** - Hybrid implementation using `split_at_mut` for safe concurrency.
* **[Heap Sort](core/sortings/src/heap_sort.rs)** - $O(1)$ space complexity using implicit tree structures.


---
