pub fn bidirectional_bubble_sort<T: PartialOrd>(v: &mut [T]) {
    if v.is_empty() {
        return;
    }
    let mut swapped = true;
    let mut start = 0;
    let mut end = v.len() - 1;
    while swapped {
        swapped = false;
        for i in start..end {
            if v[i] > v[i + 1] {
                v.swap(i, i + 1);
                swapped = true;
            }
        }
        if !swapped {
            break;
        }
        swapped = false;
        end -= 1;
        for i in (start..end).rev() {
            if v[i] > v[i + 1] {
                v.swap(i, i + 1);
                swapped = true;
            }
        }
        start += 1;
    }
}
