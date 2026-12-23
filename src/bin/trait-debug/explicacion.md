¡Hagamos que tus estructuras se puedan inspeccionar derivando el rasgo Debug! Crearás un sistema de inventario sencillo en el que los artículos se puedan imprimir con fines de depuración.

Organizarás tu código en dos archivos:

inventory.rs: Define una estructura Item pública con dos campos públicos: name (String) y quantity (u32). Usa el atributo #[derive(Debug)] para implementar automáticamente el rasgo Debug en tu estructura.
main.rs: Incluye tu módulo de inventario y crea una instancia de Item usando las entradas proporcionadas. Imprime el artículo con el formateador de depuración {:?} para mostrar su estructura interna.
La ventaja de derivar Debug es que Rust genera automáticamente el código de formato por ti: ¡no hace falta ninguna implementación manual! Tu estructura solo necesita el atributo y se vuelve imprimible con {:?}.

Tu salida debe mostrar el artículo en el formato de depuración de Rust:

Item { name: "{name}", quantity: {quantity} }
Por ejemplo, con las entradas Keyboard y 15:

Item { name: "Keyboard", quantity: 15 }
Recibirás dos entradas: el nombre del artículo y la cantidad (analízala como u32).
