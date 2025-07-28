use std::collections::HashMap;
pub fn mean(list: &[i32]) -> f64 {
    let mut c = 0;
    for i in list {
        c =i+c;
    }
  
    (c as f64)/(list.len() as f64) 
}

pub fn median(list: &[i32]) -> i32 {
    let mut arr :Vec<i32>  = Vec::new() ;
    for i in list {
        arr.push(*i)
    }
    arr.sort();
     let m ;
    if arr.len()%2 == 0 {
      m= (arr[arr.len()/2]+ arr[(arr.len()/2)-1])/2;
    }else {
        m = ((arr.len()+1)/2 ) as i32
    }
 m
}

pub fn mode(list: &[i32]) -> i32 {

    let mut map = HashMap::new();

    for i in list {
        if *map.get(i).unwrap_or(&-1) == -1 {
            map.insert(i , 0);
        }else{
           if let Some(v) = map.get_mut(i){
                *v=*v+1
            }
        }
    }
    
   let dep = map.iter().max_by_key(|e|e.1);
   match dep {
    Some((k,_))=> **k,
    None => 0,
   }

  

}