pub fn selection_sort<T: Ord>(arr: &mut [T]) {
    for i in 0..arr.len() {
        if let Some((reflex, _)) = arr[i..].iter().enumerate().min_by_key(|&(_, v)| v) {
            let smallest = i + reflex;
            if i != smallest {
                arr.swap(i, smallest);
            }
        }
    }
}
