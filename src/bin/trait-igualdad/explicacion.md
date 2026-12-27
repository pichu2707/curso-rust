¡Construyamos un sistema de comparación de colores que demuestre cómo los traits PartialEq y Eq permiten comparar instancias de estructuras!

Crearás dos archivos para organizar la lógica de comparación de colores:

color.rs: Define una estructura Color pública con tres campos públicos: red, green y blue (todos u8). Deriva tanto PartialEq como Eq para que dos colores puedan compararse usando ==. Al derivarlos, Rust considerará que dos colores son iguales solo si los tres componentes RGB coinciden exactamente.
main.rs: Incluye tu módulo de colores y crea dos instancias de Color usando las entradas proporcionadas. Compáralas usando == e imprime si coinciden o no.
Tu salida debe indicar si los dos colores son iguales:

Color 1: rgb({r1}, {g1}, {b1})
Color 2: rgb({r2}, {g2}, {b2})
Colors match: {true/false}
Por ejemplo, con las entradas 255, 128, 0, 255, 128, 0:

Color 1: rgb(255, 128, 0)
Color 2: rgb(255, 128, 0)
Colors match: true
Y con las entradas 100, 100, 100, 200, 200, 200:

Color 1: rgb(100, 100, 100)
Color 2: rgb(200, 200, 200)
Colors match: false
Recibirás seis entradas: los valores RGB del primer color (tres valores), seguidos de los valores RGB del segundo color (tres valores). Analiza cada uno como u8.
