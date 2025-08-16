pub fn get_products(arr: Vec<usize>) -> Vec<usize> {
    if arr.len() == 1 {
        return Vec::new();
    }
    arr.iter()
        .map(|n| {
            let n = arr.iter().filter(|nb| *nb != n).collect::<Vec<_>>();
            let mut c = 1;
            n.iter().for_each(|f| c *= *f);
            c
        })
        .collect::<Vec<_>>()
}
