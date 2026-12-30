// Recibirás dos entradas. La primera entrada es un número (como una cadena), y la segunda entrada es un indicador de estado (success o failure). Crea un Result<i32, &'static str> basado en el estado. Si el estado es success, crea un Ok que contenga el número analizado. Si el estado es failure, crea un Err con el mensaje "Operation failed". Usa .is_ok() y .is_err() para verificar el estado del resultado e imprimir el mensaje apropiado.
//
// Requerimientos:
//
// Lee la primera entrada (número) y elimina los espacios en blanco
// Analiza la primera entrada a i32
// Lee la segunda entrada (estado) y elimina los espacios en blanco
// Crea una variable Result<i32, &'static str>:
// Si el estado es success, asigna Ok(parsed_number)
// Si el estado es failure, asigna Err("Operation failed")
// Usa .is_ok() para verificar si el resultado es exitoso:
// Si es verdadero, imprime: Success detected
// Usa .is_err() para verificar si el resultado es un error:
// Si es verdadero, imprime: Error detected
// Entrada:
//
// Primera línea: Un número (por ejemplo, 42)
// Segunda línea: Ya sea success o failure
// Salida:
//
// Si el estado es success: Success detected
// Si el estado es failure: Error detected
//
use std::io;

fn solution(parsed_number: i32, status: &str) -> Result<i32, &'static str> {
    if status=="success" {
        Ok(parsed_number)
    } else {
        Err("Operation failed")
    }
 }

fn main() {
    // Leer la primera entrada (número)
    let mut number_input = String::new();
    io::stdin().read_line(&mut number_input).expect("Failed to read line");
    let number_input = number_input.trim();
    
    // Convertir el número a i32
    let parsed_number: i32 = number_input.parse().expect("Failed to parse number");
    
    // Leer la segunda entrada (estado)
    let mut status = String::new();
    io::stdin().read_line(&mut status).expect("Failed to read line");
    let status = status.trim();
    
    // TODO: Crear un Result<i32, &'static str> basado en el estado
    // Si el estado es "success", crear Ok(parsed_number)
    // Si el estado es "failure", crear Err("Operation failed")
    let result = solution(parsed_number, status);
        if result.is_ok() {
            println!("Success detected");
        }
        if result.is_err() {
            println!("Error detected");

        }

