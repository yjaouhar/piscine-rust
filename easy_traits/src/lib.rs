#[derive(Clone)]
pub struct StringValue {
    pub value: String,
}

pub trait AppendStr {
    fn append_str(&mut self, str_to_append: String) -> Self;

    fn append_number(&mut self, nb_to_append: f64) -> Self;

    fn remove_punctuation_marks(&mut self) -> Self;
}

impl AppendStr for StringValue {
   fn append_str(&mut self, str_to_append: String) -> Self {
        self.value.push_str(str_to_append.as_str());
        // self
        Self { value: self.value.clone() }
   }
   fn append_number(&mut self, nb_to_append: f64) -> Self {
    self.value.push_str(nb_to_append.to_string().as_str());
        Self { value: self.value.clone() }
   }

    fn remove_punctuation_marks(&mut self) -> Self {
        let mut new = String::new();
        for i in self.value.chars(){
            if i != '.' && i !=',' && i !='?'  && i !='!'{
                new.push(i)
            }
        }
        self.value = new;
        Self { value: self.value.clone() }
    }
}