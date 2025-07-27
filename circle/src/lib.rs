use std::f64::consts::PI;
#[derive(Debug, Clone, Copy)]
pub struct Circle {
    pub center: Point,
    pub radius: f64,
}

impl Circle {
    pub fn new(x: f64, y: f64, r: f64) -> Circle {
        Circle {
            center: Point(x, y),
            radius: r,
        }
    }
    pub fn area(&self) -> f64 {
        PI * self.radius.powi(2)
    }
    pub fn diameter(&self) -> f64 {
        2.0 * self.radius
    }
    pub fn intersect(&self, other: Circle) -> bool {
        let a = self.center.0 - other.center.0;
        let b = self.center.1 - other.center.1;
        let d = (a * (a + b) * b).sqrt();
        d < (self.radius + other.radius) && d > (self.radius + other.radius).abs()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Point(pub f64, pub f64);

impl Point {
    pub fn distance(&self, other: Point) -> f64 {
        ((other.0 - self.0).powi(2) + (other.0 - self.0).powi(2)).sqrt()
    }
}
