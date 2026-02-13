pub fn merge_sort(slice: &mut [u32]) {
    let mut buffer = vec![0; slice.len()];
    merge_rec(slice, &mut buffer);
}

fn merge_rec(slice: &mut [u32], buffer: &mut [u32]) {
    let len = slice.len();
    if len <= 1 {
        return;
    }
    let mid = len / 2;
    let (left, right) = slice.split_at_mut(mid);
    let (lbuf, rbuf) = buffer.split_at_mut(mid);
    merge_rec(left, lbuf);
    merge_rec(right, rbuf);
    merge(left, right, buffer);
    slice.copy_from_slice(buffer);
}

fn merge(left: &[u32], right: &[u32], target: &mut [u32]) {
    let (mut i, mut j, mut k) = (0, 0, 0);
    while i < left.len() && j < right.len() {
        if left[i] <= right[j] {
            target[k] = left[i];
            i += 1;
        } else {
            target[k] = right[j];
            j += 1;
        }
        k += 1;
    }
    if i < left.len() {
        target[k..].copy_from_slice(&left[i..]);
    }
    if j < right.len() {
        target[k..].copy_from_slice(&right[j..]);
    }
}
