fn main() {
    
let code = "NTX542END";
let mut sume = 0;
// 1. Vamos a encontrar donde empieza "NTX"
if let Some(pos_ntx) = code.find("NTX") {
    // 2. Buscamos donde empieza "END"
    if let Some(pos_end) = code.find("END") {
        // El número empieza justo después de NTX
        let inicio_numero = pos_ntx+3;
        let fin_numero = pos_end;

        // Sacamos los números usando los índices
        let numero_text = &code[inicio_numero..fin_numero];
        for i in numero_text.chars() {
            if let Some(digito) = i.to_digit(10){
                sume += digito;
            }
        }
        print!("{}", sume);
    }
}
}
