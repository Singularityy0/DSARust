pub fn bidirectional_bubble_sort_shifting<T: PartialOrd>(v: &mut [T]) {
    if v.len() <= 1 {
        return;
    }

    let mut start = 0;
    let mut end = v.len() - 1;

    while start < end {
        let mut end2 = start;
        for i in start..end {
            if v[i] > v[i + 1] {
                v.swap(i, i + 1);
                end2 = i;
            }
        }
        end = end2;
        if start >= end {
            break;
        }
        let mut new_start = end;
        for i in (start..end).rev() {
            if v[i] > v[i + 1] {
                v.swap(i, i + 1);
                new_start = i;
            }
        }
        start = new_start + 1;
    }
}
