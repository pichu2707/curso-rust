mod coordinates;

use coordinates::{GridPoint, NamedLocation};

fn main() {
    // Leer entradas
    let mut input1 = String::new();
    std::io::stdin()
        .read_line(&mut input1)
        .expect("Failed to read line");
    let x: i32 = input1.trim().parse().expect("Invalid number");

    let mut input2 = String::new();
    std::io::stdin()
        .read_line(&mut input2)
        .expect("Failed to read line");
    let y: i32 = input2.trim().parse().expect("Invalid number");

    let mut input3 = String::new();
    std::io::stdin()
        .read_line(&mut input3)
        .expect("Failed to read line");
    let name = input3.trim().to_string();

    // TODO: Crea una instancia de GridPoint con x e y
    let gridpoint = GridPoint { x, y };
    // TODO: Demuestra la copia implícita asignando a otra variable
    // (GridPoint implementa Copy, por lo que esto crea una copia automáticamente)
    let copied_point = gridpoint;
    // TODO: Imprime el punto original y el copiado
    // Format: "Original point: ({x}, {y})"
    // Formato: "Copied point: ({x}, {y})"
    println!("Original point: ({}, {})", gridpoint.x, gridpoint.y);
    println!("Copied point: ({}, {})", copied_point.x, copied_point.y);
    // TODO: Crea una instancia de NamedLocation con name, x e y
    let namedlocation = NamedLocation { name, x, y };
    // TODO: Demuestra el clone explícito (NamedLocation solo implementa Clone, no Copy)
    // Usa .clone() para crear un duplicado
    let cloned_location = namedlocation.clone();
    // TODO: Print original and cloned location
    // Format: "Original location: {name} at ({x}, {y})"
    // Format: "Cloned location: {name} at ({x}, {y})"
    println!(
        "Original location: {} at ({}, {})",
        namedlocation.name, namedlocation.x, namedlocation.y
    );
    println!(
        "Cloned location: {} at ({}, {})",
        cloned_location.name, cloned_location.x, cloned_location.y
    );
}
