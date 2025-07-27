 use std::collections::HashMap;
pub fn word_frequency_counter<'a>(words: &[&'a str])  -> HashMap<&'a str, usize> {
    let mut map  = HashMap::new();
        

    for i in words{
        let c = words.iter().filter(|&x| x == i).count();
        map.insert(*i , c);
        
    }
    map
}
// println! ("----> {:?}" , map);

pub fn nb_distinct_words(frequency_count: &HashMap<&str, usize>) -> usize {
frequency_count.len()
}

