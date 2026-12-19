mod describable;
mod items;

use describable::Describable;
use items::{Book, Movie};

fn main() {
    // Lee las entradas
    let mut title = String::new();
    std::io::stdin()
        .read_line(&mut title)
        .expect("Failed to read line");
    let title = title.trim().to_string();

    let mut name = String::new();
    std::io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");
    let name = name.trim().to_string();

    // TODO: Crea una instancia de Book con el title
    let book = Book { title };
    // TODO: Crea una instancia de Movie con el name

    let film = Movie { name };
    // TODO: Crea una instancia de Movie con el name
    println!("{}", film.describe());
    // TODO: Imprime la descripción del libro

    println!("{}", book.describe());
    // TODO: Imprime la descripción de la película
}
