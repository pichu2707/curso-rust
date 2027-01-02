¡Construyamos un sistema de inspección de productos que requiera que los artículos tengan varias capacidades! Crearás una función genérica que solo acepte tipos que implementen tanto un trait personalizado como un trait estándar, y demostrarás cómo la sintaxis + combina varios límites.

Organizarás tu código en dos archivos:

product.rs: Define un trait público Inspectable con un método llamado inspect que tome &self y devuelva un String con los detalles de la inspección. Luego, crea una struct pública Gadget con los campos públicos name (String) y serial (u32). Tu Gadget debe implementar tanto Inspectable (devolviendo Inspecting: {name}) como std::fmt::Display (dando formato como {name} (SN: {serial})). Por último, crea una función genérica pública llamada full_report que acepte cualquier tipo T que implemente tanto Display como Inspectable. Esta función debe imprimir dos líneas: primero el artículo usando el formateador {} y luego el resultado de llamar a inspect().
main.rs: Incluye tu módulo de producto y crea una instancia de Gadget usando las entradas proporcionadas. Llama a full_report con tu gadget para demostrar que cumple ambos requisitos de traits.
La ventaja de los límites múltiples es que tu función full_report puede usar las capacidades de ambos traits: mostrar el artículo de forma atractiva Y obtener los detalles de la inspección, todo garantizado en tiempo de compilación.

El resultado debe mostrar tanto el formato de visualización como el resultado de la inspección:

{name} (SN: {serial})
Inspecting: {name}
Por ejemplo, con las entradas Smartwatch y 98765:

Smartwatch (SN: 98765)
Inspecting: Smartwatch
Recibirás dos entradas: el nombre del gadget y el número de serie (analízalo como u32).
