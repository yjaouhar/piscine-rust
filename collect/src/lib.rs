pub fn bubble_sort(arr: &mut [i32]) {
    for i in 0..arr.len() {
        for j in 0..arr.len()-i-1{
            let a = arr[j] ;
            let b = arr[j+1];
            if a>b{
                arr[j] = b ;
                arr[j+1]=a;
            }
        }
    }
}