// TODO: Define una struct genérica pública llamada MyBox<T>
// con un campo privado 'contents' de tipo T

pub struct MyBox<T> {
    contents: T,
}
// TODO: Implementa métodos para MyBox<T>
// Recuerda: usa impl<T> MyBox<T> { ... }
impl<T> MyBox<T> {
    // TODO: Implementa los siguientes métodos:
    // - new(value: T) -> MyBox<T>: Crea un nuevo MyBox con el valor proporcionado

    pub fn new(value: T) -> Self {
        Self { contents: value }
    }
    // - peek(&self) -> &T: Devuelve una referencia al contenido

    pub fn peek(&self) -> &T {
        &self.contents
    }
    // - replace(&mut self, value: T): Reemplaza el contenido actual por un valor nuevo

    pub fn replace(&mut self, value: T) {
        self.contents = value;
    }
}
