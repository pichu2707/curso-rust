mod utils;
use std::io;
use utils::{swap, wrap_in_pair};

fn main() {
    // Lee las cuatro entradas
    let mut input1 = String::new();
    io::stdin()
        .read_line(&mut input1)
        .expect("Failed to read line");
    let num1: i32 = input1.trim().parse().expect("Invalid integer");

    let mut input2 = String::new();
    io::stdin()
        .read_line(&mut input2)
        .expect("Failed to read line");
    let str1 = input2.trim().to_string();

    let mut input3 = String::new();
    io::stdin()
        .read_line(&mut input3)
        .expect("Failed to read line");
    let num2: i32 = input3.trim().parse().expect("Invalid integer");

    let mut input4 = String::new();
    io::stdin()
        .read_line(&mut input4)
        .expect("Failed to read line");
    let str2 = input4.trim().to_string();

    // TODO: Usa wrap_in_pair con num1 e imprime el resultado
    // Formato: Pair of ints: ({value}, {value})
    let pair_int = wrap_in_pair(num1);

    println!("Pair of ints: ({}, {})", pair_int.0, pair_int.1);
    // TODO: Usa wrap_in_pair con str1 e imprime el resultado
    // Formato: Pair of strings: ({value}, {value})
    let pair_str = wrap_in_pair(str1);

    println!("Pair of strings: ({}, {})", pair_str.0, pair_str.str1);
    // TODO: Usa swap con num2 y str2, luego imprime el resultado intercambiado
    // Formato: Swapped: ({string}, {int})
    let swapped = swap(num2, str2);

    println!("Swapped: ({}, {})", swapped.0, swapped.1);
}
