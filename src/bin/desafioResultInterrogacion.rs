// Recibirás dos entradas. La primera entrada es una cadena que debe analizarse como un entero, y la segunda entrada es otra cadena que también debe analizarse como un entero. Crea una función llamada add_numbers que tome dos segmentos de cadena como parámetros y devuelva un Result<i32, std::num::ParseIntError>. Dentro de la función, usa el operador ? para analizar ambas cadenas y devolver su suma envuelta en Ok. Llama a la función con las dos entradas y maneja el resultado usando match.
//
// Requisitos:
//
// Lee la primera entrada (el primer número como cadena) y elimina los espacios en blanco
// Lee la segunda entrada (el segundo número como cadena) y elimina los espacios en blanco
// Crea una función add_numbers que tome dos parámetros &str y devuelva Result<i32, std::num::ParseIntError>
// Dentro de la función, analiza la primera cadena como i32 usando el operador ?
// Analiza la segunda cadena como i32 usando el operador ?
// Devuelve Ok(sum), donde sum es la suma de ambos números analizados
// Llama a la función con las dos cadenas de entrada
// Usa una expresión match para manejar el Result
// En la rama Ok(value), imprime: Sum: [value]
// En la rama Err(_), imprime: Parsing error
// Entrada:
//
// Primera línea: una cadena que representa un número (por ejemplo, 15)
// Segunda línea: una cadena que representa otro número (por ejemplo, 27)
// Salida:
//
// Si ambas cadenas son números válidos: Sum: [result]
// Si alguna de las cadenas no se puede analizar: Parsing error
//
use std::io;
use std::num::ParseIntError;

fn add_numbers(num1: &str, num2: &str) -> Result<i32, ParseIntError> {
    let number1 = num1.parse::<i32>()?;
    let number2 = num2.parse::<i32>()?;

    Ok(number1 + number2)
}

fn main() {
    // Lee la primera entrada
    let mut input1 = String::new();
    io::stdin()
        .read_line(&mut input1)
        .expect("Failed to read line");
    let input1 = input1.trim();

    // Lee la segunda entrada
    let mut input2 = String::new();
    io::stdin()
        .read_line(&mut input2)
        .expect("Failed to read line");
    let input2 = input2.trim();

    let result = add_numbers(input1, input2);

    match result {
        Ok(value) => println!("Sum: {}", value),
        Err(_) => println!("Parsing error"),
    }
}
