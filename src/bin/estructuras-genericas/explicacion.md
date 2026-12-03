¡Construyamos un contenedor genérico que pueda contener cualquier tipo de valor! Crearás una estructura Container que demuestra cómo los genéricos hacen que tu código sea flexible y reutilizable.

Organizarás tu código en dos archivos:

container.rs: Define una estructura genérica pública llamada Container<T> con un único campo público item de tipo T. Este contenedor debe poder contener cualquier tipo: enteros, números de coma flotante, cadenas o cualquier otra cosa.
main.rs: Incluye tu módulo de contenedor y demuestra su flexibilidad creando contenedores que contienen diferentes tipos de datos. Crearás tres contenedores y mostrarás lo que contiene cada uno.
En tu archivo principal, crea los siguientes contenedores:

Un contenedor que contenga un valor entero (la primera entrada, analizada como i32)
Un contenedor que contenga un valor de coma flotante (la segunda entrada, analizada como f64)
Un contenedor que contenga una cadena (la tercera entrada, conservada como String)
Tu salida debe mostrar el contenido de cada contenedor con este formato:

Integer container: {value}
Float container: {value}
String container: {value}
Por ejemplo, con las entradas 42, 3.14 y hello:

Integer container: 42
Float container: 3.14
String container: hello
Observa cómo la misma definición de Container<T> funciona para los tres tipos diferentes: ¡ese es el poder de los genéricos!

Recibirás tres entradas: un valor entero, un valor de coma flotante y un valor de cadena.
