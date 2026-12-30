// Recibirás dos entradas. La primera entrada es un número (como cadena) y la segunda entrada es otro número (como cadena). Crea una función que intente dividir el primer número entre el segundo y devuelva un Result<f64, &'static str>. Si el segundo número es cero, devuelve un Err con el mensaje "Division by zero". De lo contrario, devuelve Ok con el resultado de la división. Usa una expresión match para gestionar los casos Ok y Err e imprimir el mensaje correspondiente.
//
// Requisitos:
//
// Lee la primera entrada (dividendo) y elimina los espacios en blanco
// Analiza la primera entrada como f64
// Lee la segunda entrada (divisor) y elimina los espacios en blanco
// Analiza la segunda entrada como f64
// Crea una función que reciba dos parámetros f64 y devuelva Result<f64, &'static str>
// Dentro de la función, comprueba si el divisor es 0.0:
// Si es así, devuelve Err("Division by zero")
// Si no, devuelve Ok(dividend / divisor)
// Llama a la función con los dos números analizados
// Usa una expresión match para gestionar el Result
// En la rama Ok(value), imprime: Result: [value]
// En la rama Err(error), imprime: Error: [error]
// Entrada:
//
// Primera línea: Un número que representa el dividendo (por ejemplo, 10.0)
// Segunda línea: Un número que representa el divisor (por ejemplo, 2.0)
// Salida:
//
// Si la división tiene éxito: Result: [result]
// Si se divide entre cero: Error: Division by zero
//

use std::io;

// TODO: Crea tu función de división aquí que devuelva Result<f64, &'static str>


fn solution(dividend: f64, divisor: f64) -> Result<f64, &'static str> {
    if divisor == 0.0 {
        Err("Division by zero")
    } else {
        Ok(dividend / divisor)
    }
}
fn main() {
    let mut dividend_input = String::new();
    io::stdin()
        .read_line(&mut dividend_input)
        .expect("Failed to read line");

    let dividend: f64 = dividend_input
        .trim()
        .parse()
        .expect("Invalid number");

    let mut divisor_input = String::new();
    io::stdin()
        .read_line(&mut divisor_input)
        .expect("Failed to read line");

    let divisor: f64 = divisor_input
        .trim()
        .parse()
        .expect("Invalid number");

    let result = solution(dividend, divisor);

    match result {
        Ok(value) => println!("Result: {}", value),
        Err(error) => println!("Error: {}", error),
    }
}
