¡Definamos tu primer trait! Un trait establece un contrato: una promesa de que cualquier tipo que lo implemente proporcionará un comportamiento específico. Crearás un trait Summarizable que distintos tipos pueden implementar para proporcionar un resumen de sí mismos.

Organizarás tu código en dos archivos:

summary.rs: Define un trait público llamado Summarizable con una única firma de método: summarize(&self) -> String. Recuerda que, en una definición de trait, solo declaras la firma del método con un punto y coma: sin cuerpo. Esto le indica a Rust: «cualquier tipo que implemente este trait debe proporcionar un método summarize que devuelva un String».
main.rs: Incluye tu módulo de resumen e imprime un mensaje que confirme que tu trait está definido. Como todavía no hemos aprendido a implementar traits (¡esa es la próxima lección!), simplemente verificarás que tu trait se compile correctamente.
En tu archivo principal, imprime el siguiente mensaje para confirmar que la definición de tu trait es válida:

Summarizable trait defined successfully!
Este desafío se centra únicamente en la sintaxis de definición de traits: la palabra clave trait, el nombre del trait y la declaración de firmas de métodos sin implementaciones. En la próxima lección, ¡aprenderás a hacer que las estructuras implementen este trait!


