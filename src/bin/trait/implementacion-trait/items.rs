use crate::describable::Describable;

// TODO: Define una struct pública Book con un campo público 'title' de tipo String

pub struct Book {
    pub title: String,
}
// TODO: Define una struct pública Movie con un campo público 'name' de tipo String
pub struct Movie {
    pub name: String,
}
// TODO: Implementa el trait Describable para Book
// El método describe debería devolver "Book: {title}"
impl Describable for Book {
    fn describe(&self) -> String {
        format!("Book: {}", self.title)
    }
}

// TODO: Implementa el trait Describable para Movie
// El método describe debería devolver "Film: {name}"
impl Describable for Movie {
    fn describe(&self) -> String {
        format!("Film: {}", self.name)
    }
}
