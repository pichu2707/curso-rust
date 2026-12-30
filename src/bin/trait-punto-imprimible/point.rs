
use std::fmt;

// TODO: Define una struct Point pública con campos públicos x e y (ambos i32)
// Deriva los traits Debug y PartialEq automáticamente
#[derive(Debug, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

// TODO: Implementa el trait Display para Point manualmente
// El formato debería ser: (x, y)
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // TODO: Write the formatted output
        write!(f, "({}, {})", self.x, self.y)
    }
}
