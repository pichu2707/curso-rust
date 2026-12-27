mod color;

use color::Color;

fn main() {
    // Lee los seis valores RGB
    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let r1: u8 = input.trim().parse().expect("Invalid input");

    input.clear();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let g1: u8 = input.trim().parse().expect("Invalid input");

    input.clear();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let b1: u8 = input.trim().parse().expect("Invalid input");

    input.clear();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let r2: u8 = input.trim().parse().expect("Invalid input");

    input.clear();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let g2: u8 = input.trim().parse().expect("Invalid input");

    input.clear();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let b2: u8 = input.trim().parse().expect("Invalid input");

    // TODO: Crea dos instancias de Color usando los valores parseados
    let color1 = Color {
        red: r1,
        green: g1,
        blue: b1,
    };

    let color2 = Color {
        red: r2,
        green: g2,
        blue: b2,
    };

    // TODO: Imprime Color 1 en el formato: Color 1: rgb(r, g, b)
    println!(
        "Color 1: rgb({}, {}, {})",
        color1.red, color1.green, color1.blue
    );
    // TODO: Imprime Color 2 en el formato: Color 2: rgb(r, g, b)

    println!(
        "Color 2: rgb({}, {}, {})",
        color2.red, color2.green, color2.blue
    );
    // TODO: Compare the two colors using == and print: Colors match: {true/false}
    println!("Colors match: {}", color1 == color2)
}
