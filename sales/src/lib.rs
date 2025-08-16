#[derive(Debug, Clone, PartialEq)]
pub struct Store {
    pub products: Vec<(String, f32)>,
}
impl Store {
    pub fn new(products: Vec<(String, f32)>) -> Store {
        Store { products }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cart {
    pub items: Vec<(String, f32)>,
    pub receipt : Vec<f32>
}

impl Cart {
    pub fn new( ) -> Cart {
        Cart { items: Vec::new() , receipt : Vec::new()}
    }
    pub fn insert_item(&mut self, s: &Store, ele: String) {
        s.products.iter().for_each(|f| {
                if f.0==ele{
                    self.items.push(f.clone());
                };
        });
    }
    pub fn generate_receipt(&mut self) -> Vec<f32> {
        let mut arr = self.items.iter().map(|f|f.1).collect::<Vec<_>>();
        arr.sort_by(|a, b| a.partial_cmp(&b).unwrap());
       self.receipt =  arr.clone();
       arr
        
    }
}
