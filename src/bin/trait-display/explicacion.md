¡Creemos un sistema de visualización de productos fácil de usar! Mientras que Debug muestra la estructura sin procesar de tus datos, el trait Display te permite crear una salida pulida y legible para las personas, perfecta para los usuarios finales.

Organizarás tu código en dos archivos:

product.rs: Define una estructura pública Product con dos campos públicos: name (String) y price (f64). Implementa el trait Display para tu estructura de modo que se formatee como {name} - ${price}. Recuerda importar std::fmt y usar la macro write! dentro de tu método fmt.
main.rs: Importa tu módulo de productos y crea una instancia de Product usando las entradas proporcionadas. Imprime el producto usando el formateador estándar {} para mostrar tu salida de visualización personalizada.
El trait Display requiere que implementes manualmente el método fmt: Rust no puede derivarlo automáticamente como Debug. Esto te da control total sobre cómo aparece tu tipo para los usuarios.

Tu salida debe mostrar el producto en un formato limpio y fácil de usar:

{name} - ${price}
Por ejemplo, con las entradas Wireless Mouse y 29.99:

Wireless Mouse - $29.99
Recibirás dos entradas: el nombre del producto y el precio (analízalo como f64).
