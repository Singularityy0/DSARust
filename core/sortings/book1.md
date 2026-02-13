# Sortings
Ok so most of the time when doing competitive programming , I either use 
```rust 
sort()
```
or 
```rust
sort_unstable()
```
which is more than suffice but I just reinvented the wheel many times only to find out the car already came with tires. so why write sorting algorithms?
well, me personally wanted to be comfortable with idiomatic rust code scripting, and oh yes! knowing the major 5 sorting algorithms is necessary for passing the OAs(Open assesment) or any other DSA round for intern/job.
More abstractly after investing a few hours investing in implementing and optimizing and asking myself "can I write this in this way?". I can say that it is gonna help in Real world applications , imagine this when my production server runs out of memory, I won't just stare at the screen and look for some inbuilt sort function I'll ask myself again "Am I allocating too much in our data processing loops?" because I've felt that pain in Merge Sort.

a few things I observed,while i was performing tests for my bubble sort algos.
```bash
Optimized Bubble Sort:  17.36s
Bidirectional Bubble Sort:   177.72ms
Shifting Bounds Sort:   132.86ms
test tests::benchmark_sorting_performance ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 28.55s
  Doc-tests sortings
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s 
```

* Note: Bidirectional Bubble short was able to perform much faster than bubble sort because the array I generated list such that lower value comes at last, which i believe is nightmarish for bubble sort.

The Bidirectional_bubble_sort() was 98x faster than the optimized_bubble_sort(), why? as I told you earlier , suppose element 1 was at the very end of the list, now the standard Bubble Sort has to run the entire loop 2,000 times BUT! the bidirectional_bubble_sort, instead of 2,000 passes to get the 1 to the front, it took 1 pass.

The Bidirectional_bubble_short_shifting() was 25x faster than Bidirectional_bubble_short().
In a reversed list, every time you complete a pass, you aren't just placing one item you often leave a trail of partially sorted items behind you. The Shifting Bounds algorithm noticed this and "jumped" its start/end markers past that trail, skipping thousands of unnecessary comparisons that the standard Shaker was still diligently checking.

still all the algos are ``` O(N^2)```

lets discuss each algorithm and how they were implemeted using rust idiomatic ways and their Time complexities.

## Bubble Sort & Its Cousins
**Time Complexity: O(N2) | Space: O(1)** 
The logic is simple, iterate through the list, compare neighbors, and swap if they are wrong. Rinse and repeat.

### Rust Implementation
Writing this in Rust was straightforward, but the "Optimized" version taught me to respect bounds. I used a simple boolean flag sorted to break early if no swaps happened (Best Case: O(N)).
The real fun began with Bidirectional. The main hurdle here was managing the start and end pointers. Since Rust is strict about ranges, I had to ensure my indices didn't cross over or go out of bounds. The "Shifting Bounds" variant was the MVP, remembering exactly where the last swap happened and shrinking the window dynamically.

## Selection Sort
**Time Complexity: O(N2) | Space: O(1)**

 Bubble Sort though very simple is bit frantic,constantly swapping things, Selection Sort is bit like chill observer. It scans the entire unsorted list, finds the absolute smallest item, and makes one definitive swap to put it in place.
 
 ### Rust Implementation
 I tried to be clever with iterators (min_by_key).also, enumerate() gives indices relative to the slice, not the original array, so I had to do some simple math: 
 ```rust
 let smallest = i + reflex;
 ```
 While still O(N^2), it performs way fewer write operations than Bubble Sort, which matters if writing to memory is expensive.
 
 ## Insertion Sort
 **Time Complexity: O(N2) | Space: O(1)**
 This is how most people sort cards in their hands. You take a card and slide it back until it fits. so logic was simple slide elements backward until they fit.

### Rust Implementation
This one nearly crashed my logic. In C/C++, you typically write 
```c
while (j >= 0 && arr[j] > k)
```
But in Rust, array indices are usize (unsigned). They cannot be negative.
So, when j reached 0 and I tried j -= 1, Rust panicked with an integer underflow.
The idiomatic fix? Don't "shift" elements by copying. Use swap!
``` rust
while j > 0 && arr[j] < arr[j - 1] {
    arr.swap(j, j - 1);
    j -= 1;
}
```
Its safer, cleaner, and keeps the borrow checker happy.

# Breaking the O(N^2) Wall
Now we enter the Da Big leagues. To handle 200,000 items, we needed better math.

## Merge Sort
**Time Complexity: O(NlogN) | Space: O(N)**
This is the divide and conquer algo. We split the array in half recursively and then merge the sorted halves.

### Rust Implementation 
My first attempt was allocating a new Vec<T> inside every recursive call.
The logic worked, but the performance was killed by thousands of heap allocations.
so I allocated a single "scratch buffer" Vec once at the top level and passed it down as a mutable slice (&mut [T]). This taught me that in Rust, passing slices is almost always better than passing owning Vectors.
``split_at_mut`` to defeat the Borrow Checker.
The hardest part of writing Merge Sort in Rust is that you cannot have two mutable references to the same slice.
The followiing wont compile.
```rust 
let left = &mut v[0..mid]; let right = &mut v[mid..];
```
so 
```rust
let (left, right) = v.split_at_mut(mid);
```
It uses unsafe internally to verify the split point is valid, then returns two disjoint mutable slices. This proves to the compiler that left and right do not overlap, allowing us to recurse safely on both.
 
 
## Quick Sort
**Time Complexity: O(NlogN) | Space: O(logN)**

Logic is pick a pivot, put smaller stuff on left, bigger stuff on right.

### Rust Implementation
This was tricky because of Ownership. I couldnt just create left and right arrays (too slow), and I couldnt easily mutate the array while iterating over it (Borrow Checker yells)..
The savior was 
```rust
arr.split_at_mut(p);
```
This safe Rust function allowed me to split one mutable slice into two distinct mutable slices that I could pass to recursive calls without the compiler complaining about aliasing mutable references.
I also learned that if you pick the first element as a pivot on a sorted list you crash with a Stack Overflow. Random pivot or Median of Three is non negotiable here.
