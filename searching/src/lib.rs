pub fn search(array: &[i32], key: i32) -> Option<usize> {
    for (i, c) in array.into_iter().enumerate().rev() {
        if *c == key {
            return  Some(i);
        }
    }
None
}
