use std::fmt::Debug;
pub fn bubble_sort<T: PartialOrd + Debug>(v: &mut [T]) {
    for _p in 0..v.len() {
        println!("{:?}", v);
        let mut sorted = true;
        for i in 0..(v.len() - 1) {
            if v[i] > v[i + 1] {
                v.swap(i, i + 1);
                sorted = false;
            }
        }
        if sorted {
            return;
        }
    }
}
