mod product;

use product::Product;

fn main() {
    let mut name = String::new();
    std::io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");
    let name = name.trim().to_string();

    let mut price_input = String::new();
    std::io::stdin()
        .read_line(&mut price_input)
        .expect("Failed to read line");
    let price: f64 = price_input.trim().parse().expect("Failed to parse price");

    // TODO: Crea una instancia de Product con el name y el price
    let product = Product { name, price };
    // TODO: Imprime el product usando el formateador {}
    println!("{}", product);
}
