// TODO: Define una struct genérica pública Point&lt;T&gt; con campos públicos x e y
pub struct Point<T> {
    pub x: T,
    pub y: T,
}
// TODO: Implementa métodos para Point&lt;T&gt;
impl<T> Point<T> {
    // TODO: Implementa la función asociada new
    // pub fn new(...) -> Self { ... }
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

// TODO: Implementa el método translate
// Esto requiere que T soporte la adición y la copia
// Usa el bound: T: std::ops::Add&lt;Output = T&gt; + Copy
impl<T: std::ops::Add<Output = T> + Copy> Point<T> {
    // TODO: Implementa el método translate que devuelve un nuevo Point
    // pub fn translate(...) -> Self { ... }
    pub fn translate(&self, dx: T, dy: T) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
        }
    }
}
