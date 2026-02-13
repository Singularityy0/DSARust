pub fn quick_sort<T: Ord>(arr: &mut [T]) {
    if arr.len() <= 1 {
        return;
    }
    let p = partition(arr);
    let (left, right) = arr.split_at_mut(p);

    quick_sort(left);
    quick_sort(&mut right[1..]);
}
fn partition<T: Ord>(arr: &mut [T]) -> usize {
    let pvi = arr.len() - 1;
    let mut i = 0;
    for j in 0..pvi {
        if arr[j] <= arr[pvi] {
            arr.swap(i, j);
            i += 1;
        }
    }
    arr.swap(i, pvi);
    i
}
