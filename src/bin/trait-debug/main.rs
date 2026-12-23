mod inventory;

use inventory::Item;

fn main() {
    // Lee la entrada
    let mut name = String::new();
    std::io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");
    let name = name.trim().to_string();

    let mut quantity_str = String::new();
    std::io::stdin()
        .read_line(&mut quantity_str)
        .expect("Failed to read line");
    let quantity: u32 = quantity_str
        .trim()
        .parse()
        .expect("Failed to parse quantity");

    // TODO: Crea una instancia de Item con el name y quantity dados
    let item = Item { name, quantity };
    // TODO: Imprime el item usando el formateador de depuración {:?}
    println!("{:?}", item)
}
