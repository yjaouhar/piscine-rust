#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn swap(mut self, first: u8, second: u8) -> Color {
  let swap_value = |v: u8| {
        if v == first {
            second
        } else if v == second {
            first
        } else {
            v
        }
    };

    self.r = swap_value(self.r);
    self.g = swap_value(self.g);
    self.b = swap_value(self.b);
    self.a = swap_value(self.a);

    self
    }
}
