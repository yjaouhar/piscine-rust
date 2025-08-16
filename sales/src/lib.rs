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
    pub receipt: Vec<f32>,
}

impl Cart {
    pub fn new() -> Cart {
        Cart {
            items: Vec::new(),
            receipt: Vec::new(),
        }
    }
    pub fn insert_item(&mut self, s: &Store, ele: String) {
        s.products.iter().for_each(|f| {
            if f.0 == ele {
                self.items.push(f.clone());
            };
        });
    }
    pub fn generate_receipt(&mut self) -> Vec<f32> {
        let mut prices: Vec<f32> = self.items.iter().map(|p| p.1).collect();
        prices.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let total = prices.len();
        let free = total / 3;

        if free > 0 {
            let total_price: f32 = prices.iter().sum();
            let free_p: f32 = prices.iter().take(free).sum();
            let adjusted_total = total_price - free_p;

            let ratio = adjusted_total / total_price;
            prices = prices
                .into_iter()
                .map(|price| (price * ratio * 100.0).round() / 100.0)
                .collect();
        }

        self.receipt = prices.clone();
        prices
    }
}
