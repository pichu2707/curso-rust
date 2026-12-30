fn process_appointment_codes(codes: Vec<String>) -> Vec<i32> { // CORREGIDO: "process" con doble 's'

    // 1. Necesitamos un vector para ir guardando los checksums finales
    let mut resultados = Vec::new();
    // creamos un bucle para recorrer el código individualmente
    for i in &codes {
        // Si tiene TERMINATE el bucke acaba.
        if i == "TERMINATE" {
            break; // Si tiene terminate lo paramos.
        } else {
            // 1. Vamos a encontrar donde empieza "NTX"
            if let Some(pos_ntx) = i.find("NTX") {
                // 2. Buscamos donde empieza "END"
                if let Some(pos_end) = i.find("END") {
                    // El número empieza justo después de NTX
                    let inicio_numero = pos_ntx + 3;
                    let fin_numero = pos_end;

                    // Sacamos los números usando los índices
                    if inicio_numero <= fin_numero {
                        let numero_text = &i[inicio_numero..fin_numero];
                        if numero_text.parse::<u32>().is_err() {
                            continue;
                        }
                        let mut sume = 0;
                        for c in numero_text.chars() {
                            if let Some(digito) = c.to_digit(10) {
                                sume += digito as i32; // Convertimos el dígito a i32
                            }
                        }
                        // CORRECCIÓN: El push va aquí, FUERA del bucle de caracteres,
                        // para que meta el resultado una sola vez por cada código completo.
                        resultados.push(sume);
                    }
                }
            }
        }
    } // Fin de bucle for
    resultados
}
fn main() {
    // CORRECCIÓN: Inicializamos el Vec correctamente con Strings válidos
    let codigos = vec![
        String::from("APT001NTX123END"),
        String::from("TERMINATE")
    ];
    
    let res = process_appointment_codes(codigos);
    println!("{:?}", res); // Imprimirá: [6] (ya que 1 + 2 + 3 = 6)
}

