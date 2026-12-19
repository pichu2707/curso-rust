mod processor;
mod processors;

use processor::TextProcessor;
use processors::{FancyProcessor, SimpleProcessor};

fn main() {
    // Leer entradas
    let mut text = String::new();
    std::io::stdin()
        .read_line(&mut text)
        .expect("Failed to read line");
    let text = text.trim();

    let mut times_input = String::new();
    std::io::stdin()
        .read_line(&mut times_input)
        .expect("Failed to read line");
    let times: u32 = times_input.trim().parse().expect("Failed to parse times");

    let mut max_len_input = String::new();
    std::io::stdin()
        .read_line(&mut max_len_input)
        .expect("Failed to read line");
    let max_len: usize = max_len_input
        .trim()
        .parse()
        .expect("Failed to parse max_len");

    // Crear procesadores
    let simple = SimpleProcessor;
    let fancy = FancyProcessor;

    // TODO: Usa los procesadores para transformar el texto e imprimir los resultados
    // Imprime cuatro líneas:
    // Simple repeat: {result}
    // Simple truncate: {result}
    // Fancy repeat: {result}
    // Fancy truncate: {result}
    println!("Simple repeat: {}", simple.repeat(text, times));
    println!("Simple truncate: {}", simple.truncate(text, max_len));
    println!("Fancy repeat: {}", fancy.repeat(text, times));
    println!("Fancy truncate: {}", fancy.truncate(text, max_len));
}
