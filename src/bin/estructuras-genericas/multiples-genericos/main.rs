mod keyvalue;

use keyvalue::KeyValue;

fn main() {
    // Lee cinco entradas
    let mut input1 = String::new();
    std::io::stdin()
        .read_line(&mut input1)
        .expect("Failed to read line");
    let string_key = input1.trim().to_string();

    let mut input2 = String::new();
    std::io::stdin()
        .read_line(&mut input2)
        .expect("Failed to read line");
    let int_value: i32 = input2.trim().parse().expect("Failed to parse");

    let mut input3 = String::new();
    std::io::stdin()
        .read_line(&mut input3)
        .expect("Failed to read line");
    let replacement_int: i32 = input3.trim().parse().expect("Failed to parse");

    let mut input4 = String::new();
    std::io::stdin()
        .read_line(&mut input4)
        .expect("Failed to read line");
    let int_key: i32 = input4.trim().parse().expect("Failed to parse");

    let mut input5 = String::new();
    std::io::stdin()
        .read_line(&mut input5)
        .expect("Failed to read line");
    let string_value = input5.trim().to_string();

    // TODO: Crea un par KeyValue<String, i32> usando string_key e int_value
    let mut key_values = KeyValue::new(string_key, int_value);
    // TODO: Imprime la clave y el valor en el formato: "Key: {key}, Value: {value}"
    println!("Key: {}, Value: {}", key_values.key(), key_values.value());
    // TODO: Actualiza el valor usando set_value con replacement_int
    key_values.set_value(replacement_int);
    // TODO: Print the updated value in format: "Updated value: {value}"
    println!("Updated value: {}", key_values.value());
    // TODO: Crea un par KeyValue<i32, String> usando int_key y string_value
    let second_pair = KeyValue::new(int_key, string_value);
    // TODO: Imprime la clave y el valor de este par en el formato: "Key: {key}, Value: {value}"
    println!("Key: {}, Value: {}", second_pair.key(), second_pair.value());
}
