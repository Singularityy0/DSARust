use sortings::*;

fn main() {
    println!("--- Bubble Sort ---");
    let mut v = vec![5, 1, 4, 2, 8];
    bubble_sort(&mut v);
    println!("{:?}", v);

    println!("\n--- Optimized Bubble Sort ---");
    let mut v = vec![5, 1, 4, 2, 8];
    println!("{:?}", v);

    println!("\n--- Cocktail Shaker Sort ---");
    let mut v = vec![5, 1, 4, 2, 8];
    bidirectional_bubble_sort(&mut v);
    println!("{:?}", v);

    println!("\n--- Shifting Bounds Sort ---");
    let mut v = vec![5, 1, 4, 2, 8];
    bidirectional_bubble_sort_shifting(&mut v);
    println!("{:?}", v);

    println!("\n--- Selection Sort ---");
    let mut v = vec![64, 25, 12, 22, 11];
    selection_sort(&mut v);
    println!("{:?}", v);

    println!("\n--- Insertion Sort ---");
    let mut v = vec![64, 25, 12, 22, 11];
    insertion_sort(&mut v);
    println!("{:?}", v);

    println!("\n--- Quick Sort ---");
    let mut v = vec![7, 8, 19, 2, 3, 47631, 1, -3, 87954];
    quick_sort(&mut v);
    println!("{:?}", v);

    println!("\n--- Merge Sort ---");
    let mut v = vec![72, 9797, 9, 2, 3, 7917657, 1, -3, -879, 7861, 345];
    quick_sort(&mut v);
    println!("{:?}", v);

    println!("\n--- Heap Sort ---");
    let mut v = vec![
        209, 543, 1, 122, 13, 8591657, -121, -3762, -879, 71861, 0, 172, 45,
    ];
    quick_sort(&mut v);
    println!("{:?}", v);
}
