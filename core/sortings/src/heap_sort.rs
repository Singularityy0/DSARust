pub fn heap_sort<T: Ord>(arr: &mut [T]) {
    let len = arr.len();
    if len <= 1 {
        return;
    }
    for i in (0..len / 2).rev() {
        sift(arr, i, len);
    }
    for end in (1..len).rev() {
        arr.swap(0, end);
        sift(arr, 0, end);
    }
}
fn sift<T: Ord>(arr: &mut [T], mut root: usize, end: usize) {
    loop {
        let mut child = 2 * root + 1;
        if child >= end {
            break;
        }

        let right = child + 1;
        if right < end && arr[right] > arr[child] {
            child = right;
        }
        if arr[child] > arr[root] {
            arr.swap(child, root);
            root = child;
        } else {
            return;
        }
    }
}
