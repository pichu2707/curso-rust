mod mybox;

use mybox::MyBox;

fn main() {
    // Lee las entradas
    let mut input1 = String::new();
    std::io::stdin()
        .read_line(&mut input1)
        .expect("Failed to read line");
    let initial_int: i32 = input1.trim().parse().expect("Invalid integer");

    let mut input2 = String::new();
    std::io::stdin()
        .read_line(&mut input2)
        .expect("Failed to read line");
    let replacement_int: i32 = input2.trim().parse().expect("Invalid integer");

    let mut input3 = String::new();
    std::io::stdin()
        .read_line(&mut input3)
        .expect("Failed to read line");
    let string_value = input3.trim().to_string();

    // TODO: Crea un MyBox con el entero inicial
    let mut int_box = MyBox::new(initial_int);

    // TODO: Consulta su contenido e imprime: "Integer box contains: {value}"
    println!("Integer box contains: {}", int_box.peek());

    // TODO: Reemplaza el contenido con el entero de reemplazo
    int_box.replace(replacement_int);

    // TODO: Consulta el contenido de nuevo e imprime: "After replace: {value}"
    println!("After replace: {}", int_box.peek());

    // TODO: Crea un segundo MyBox con el valor de la cadena
    let string_box = MyBox::new(string_value);

    // TODO: Consulta el contenido de la caja de cadenas e imprime: "String box contains: {value}"
    println!("String box contains: {}", string_box.peek());
}
