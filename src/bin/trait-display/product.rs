use std::fmt::{self, write};

// TODO: Define una struct pública Product con campos públicos:
// - name: String
// - price: f64
pub struct Product {
    pub name: String,
    pub price: f64,
}
// TODO: Implementa el trait Display para Product
// El formato debe ser: {name} - ${price}
// Usa la macro write! dentro del método fmt

impl fmt::Display for Product {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} - ${}", self.name, self.price)
    }
}
