¡Construyamos un sistema de almacenamiento de clave-valor que demuestre el poder de múltiples tipos genéricos! Crearás una estructura KeyValue que puede emparejar dos tipos cualesquiera, perfecta para asociar etiquetas con datos, identificadores con objetos o cualquier otra combinación.

Organizarás tu código en dos archivos:

keyvalue.rs: Define una estructura genérica pública llamada KeyValue<K, V> con dos campos privados: key de tipo K y value de tipo V. Implementa métodos para trabajar con esta estructura:
Una función asociada new que crea un KeyValue a partir de una clave y un valor
Un método key que devuelve una referencia a la clave
Un método value que devuelve una referencia al valor
Un método set_value que reemplaza el valor actual por uno nuevo
main.rs: Incorpora tu módulo y demuestra cómo la misma definición de estructura funciona con diferentes combinaciones de tipos. Crearás pares de clave-valor con tipos mixtos para mostrar la flexibilidad de los múltiples tipos genéricos.
En tu archivo principal, crea y trabaja con los siguientes pares de clave-valor:

Un par con una clave de tipo cadena y un valor entero (la primera entrada como clave, la segunda entrada analizada como i32 como valor)
Imprime la clave y el valor
Actualiza el valor a un nuevo entero (la tercera entrada analizada como i32)
Imprime el valor actualizado
Crea un segundo par con una clave entera y un valor de tipo cadena (la cuarta entrada analizada como i32 como clave, la quinta entrada como valor)
Imprime la clave y el valor de este par
Tu salida debe seguir este formato:

Key: {key}, Value: {value}
Updated value: {value}
Key: {key}, Value: {value}
Por ejemplo, con las entradas name, 42, 100, 7 y lucky:

Key: name, Value: 42
Updated value: 100
Key: 7, Value: lucky
Observa cómo el primer par usa KeyValue<String, i32>, mientras que el segundo usa KeyValue<i32, String>: ¡la misma estructura, diferentes combinaciones de tipos!

Recibirás cinco entradas: una clave de tipo cadena, un valor entero, un entero de reemplazo, una clave entera y un valor de tipo cadena.
