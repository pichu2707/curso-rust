
mod product;

use product::{Gadget, full_report};

fn main() {
    // Lee las entradas
    let mut name = String::new();
    std::io::stdin().read_line(&mut name).expect("Failed to read line");
    let name = name.trim().to_string();
    
    let mut serial_input = String::new();
    std::io::stdin().read_line(&mut serial_input).expect("Failed to read line");
    let serial: u32 = serial_input.trim().parse().expect("Failed to parse serial");
    
    // TODO: Crea una instancia de Gadget con el nombre y el número de serie
    let gadget = Gadget { name, serial };    
    // TODO: Llama a full_report con tu gadget
    full_report(gadget)
}
