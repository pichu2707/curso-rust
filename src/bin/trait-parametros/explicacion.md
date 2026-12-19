¡Construyamos un conjunto de herramientas para manipular cadenas donde diferentes procesadores puedan transformar el texto a su manera! Crearás un trait TextProcessor con métodos que aceptan parámetros y después lo implementarás para dos tipos de procesadores diferentes.

Organizarás tu código en tres archivos:

processor.rs: Define un trait público TextProcessor con dos métodos que aceptan parámetros:
repeat(&self, text: &str, times: u32) -> String: repite el texto indicado un número específico de veces
truncate(&self, text: &str, max_len: usize) -> String: acorta el texto hasta la longitud máxima indicada
processors.rs: Crea dos estructuras públicas que implementen tu trait:
SimpleProcessor: una estructura unitaria que repite el texto con espacios entre cada repetición (por ejemplo, "Hi" repetido 3 veces se convierte en "Hi Hi Hi") y trunca simplemente cortando en la longitud máxima
FancyProcessor: una estructura unitaria que repite el texto con " * " entre las repeticiones (por ejemplo, "Hi" repetido 3 veces se convierte en "Hi * Hi * Hi") y trunca añadiendo "..." si el texto se acortó (solo si el texto original era más largo que max_len)
main.rs: Une tus módulos y demuestra cómo los mismos métodos del trait producen resultados diferentes según el procesador que uses.
En tu archivo principal, crea ambos procesadores y usa las entradas para probarlos. Recibirás tres entradas: una cadena de texto, un número de repeticiones y una longitud máxima.

Imprime cuatro líneas que muestren el comportamiento de cada procesador:

Simple repeat: {result}
Simple truncate: {result}
Fancy repeat: {result}
Fancy truncate: {result}
Por ejemplo, con las entradas Hello, 3 y 4:

Simple repeat: Hello Hello Hello
Simple truncate: Hell
Fancy repeat: Hello * Hello * Hello
Fancy truncate: Hell...
Observa cómo ambos procesadores cumplen el mismo contrato TextProcessor, pero cada uno transforma el texto de una manera única. El trait define qué parámetros aceptan los métodos, mientras que cada implementación decide cómo usarlos.

Recibirás tres entradas: el texto que se procesará, el número de repeticiones (analízalo como u32) y la longitud máxima para el truncamiento (analízala como usize).
