¡Construyamos un módulo de utilidades con funciones genéricas que puedan trabajar con cualquier tipo! Crearás funciones independientes que muestran cómo los genéricos hacen que tu código sea flexible y reutilizable, sin vincularlo a una estructura específica.

Organizarás el código en dos archivos:

utils.rs: Crea una colección de funciones de utilidad genéricas públicas:
wrap_in_pair<T>: recibe un único valor y devuelve una tupla que contiene ese valor dos veces: (value, value). Esto requiere que el tipo implemente Clone, así que usa <T: Clone>
swap<T, U>: recibe dos valores que pueden ser de tipos diferentes y los devuelve en orden inverso en una tupla (U, T)
main.rs: Importa tu módulo de utilidades y demuestra cómo funcionan estas funciones genéricas con distintos tipos. Muestra cómo las mismas definiciones de funciones manejan números enteros, números de punto flotante y cadenas sin problemas.
En tu archivo principal, demuestra tus funciones de utilidad:

Usando wrap_in_pair con un número entero (la primera entrada, analizada como i32) e imprimiendo ambos elementos
Usando wrap_in_pair con una cadena (la segunda entrada) e imprimiendo ambos elementos
Usando swap con un número entero (la tercera entrada, analizada como i32) y una cadena (la cuarta entrada); luego, imprime el resultado intercambiado
Tu salida debe seguir este formato:

Pair of ints: ({value}, {value})
Pair of strings: ({value}, {value})
Swapped: ({string}, {int})
Por ejemplo, con las entradas 5, hello, 42 y world:

Pair of ints: (5, 5)
Pair of strings: (hello, hello)
Swapped: (world, 42)
Observa cómo wrap_in_pair funciona de la misma manera tanto con números enteros como con cadenas, y cómo swap maneja dos tipos completamente diferentes: ¡esa es la flexibilidad de las funciones genéricas!

Recibirás cuatro entradas: un número entero, una cadena, otro número entero y otra cadena.
