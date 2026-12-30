// Recibirás dos entradas. La primera entrada es un número (como una cadena), y la segunda entrada es un indicador de estado (ok o error). Crea un Result<i32, &'static str> basado en el estado. Si el estado es ok, crea un Ok que contenga el número analizado. Si el estado es error, crea un Err con el mensaje "Invalid operation". Usa .expect() con un mensaje personalizado para extraer el valor del Result e imprimirlo.

// Requisitos:
//
// Lee la primera entrada (número) y elimina los espacios en blanco
// Analiza la primera entrada a i32
// Lee la segunda entrada (estado) y elimina los espacios en blanco
// Crea una variable Result<i32, &'static str>:
// Si el estado es ok, asigna Ok(parsed_number)
// Si el estado es error, asigna Err("Invalid operation")
// Usa .expect("Failed to get value") para extraer el valor del Result
// Imprime el valor extraído en el formato: Value: [value]
// Entrada:
//
// Primera línea: Un número (por ejemplo, 75)
// Segunda línea: Ya sea ok o error
// Salida:
//
// Si el estado es ok: Value: [number]
// Si el estado es error: El programa entrará en pánico con el mensaje personalizado (no se prueba en este desafío)
// Nota: Para este desafío, los casos de prueba solo usarán el estado ok para asegurar una ejecución exitosa. El caso error causaría un pánico, que es el comportamiento esperado de .expect() al encontrar un Err.
//

use std::io;

fn solution(parsed_number: i32, status: &str)->Result<i32, &'static str> {
    if status == "ok" {
        Ok(parsed_number)
    } else {
        Err("Invalid operation")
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
        
        // TODO: Escribe tu código abajo
        let result = solution(parsed_number, status);
        let value = result.expect("Failed to get value");
            println!("Value: {}", value);
        }
    
