¡Construyamos un sistema de coordenadas que demuestre la diferencia entre los traits Copy y Clone! Crearás dos estructuras, una que se pueda copiar implícitamente y otra que requiera una clonación explícita, para ver cómo Rust gestiona la duplicación de manera diferente según los traits que derives.

Organizarás tu código en dos archivos:

coordinates.rs: Define dos estructuras públicas que representan distintos tipos de coordenadas:
GridPoint: con campos públicos x e y (ambos i32). Como solo contiene tipos primitivos, deriva tanto Copy como Clone para que se pueda copiar implícitamente al asignarlo.
NamedLocation: con un campo público name (String) y campos x/y (i32). Como contiene un String, solo puedes derivar Clone, no Copy. Esta estructura requerirá llamadas explícitas a .clone() para duplicarse.
main.rs: Incorpora tu módulo de coordenadas y demuestra cómo se comporta cada estructura de manera diferente al duplicarla. Crea instancias usando las entradas proporcionadas y, después, muestra que:
Un GridPoint se puede asignar a otra variable y ambas siguen siendo válidas (copia implícita)
Un NamedLocation debe usar .clone() para crear un duplicado mientras el original sigue siendo válido
Tu salida debe mostrar tanto los valores originales como los copiados/clonados para demostrar que ambas variables son válidas después de la duplicación:

Original point: ({x}, {y})
Copied point: ({x}, {y})
Original location: {name} at ({x}, {y})
Cloned location: {name} at ({x}, {y})
Por ejemplo, con las entradas 5, 10 y Home:

Original point: (5, 10)
Copied point: (5, 10)
Original location: Home at (5, 10)
Cloned location: Home at (5, 10)
Recibirás tres entradas: la coordenada x (analízala como i32), la coordenada y (analízala como i32) y el nombre de la ubicación.
