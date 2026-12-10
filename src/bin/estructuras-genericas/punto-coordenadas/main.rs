mod point;

use point::Point;

fn main() {
    // Leer entradas
    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let x1: i32 = input.trim().parse().expect("Invalid input");

    input.clear();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let y1: i32 = input.trim().parse().expect("Invalid input");

    input.clear();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let dx: i32 = input.trim().parse().expect("Invalid input");

    input.clear();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let dy: i32 = input.trim().parse().expect("Invalid input");

    input.clear();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let x2: f64 = input.trim().parse().expect("Invalid input");

    input.clear();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let y2: f64 = input.trim().parse().expect("Invalid input");

    // TODO: Create an integer point using x1 and y1
    // Crear un punto entero
    let p1 = Point::new(x1, y1);

    // TODO: Translate the integer point by dx and dy
    // Transladar el puntero
    let translated = p1.translate(dx, dy);

    // TODO: Crea un punto de coma flotante usando x2 y y2
    // Crear un punto de coma flotante
    let p2 = Point::new(x2, y2);
    // TODO: Imprime los resultados en el formato requerido:
    // println!("Integer point: ({}, {})", ...);
    // println!("After translation: ({}, {})", ...);
    // println!("Float point: ({}, {})", ...);
    println!("Integer point: ({}, {})", p1.x, p1.y);

    println!("After translation: ({}, {})", translated.x, translated.y);

    println!("Float point: ({}, {})", p2.x, p2.y);
}
