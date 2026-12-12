¡Demos vida a los rasgos implementándolos para distintos tipos! Crearás un rasgo Describable y lo implementarás para dos estructuras diferentes, cada una proporcionando su propia descripción única.

Organizarás tu código en tres archivos:

describable.rs: Define un rasgo público Describable con un método describe(&self) -> String.
items.rs: Crea dos estructuras públicas que implementen tu rasgo:
Book con un campo público title (String)
Movie con un campo público name (String)
Cada estructura debe implementar Describable con su propio formato de descripción único.
main.rs: Reúne tus módulos, crea instancias de ambas estructuras y llama a sus métodos describe para mostrar cómo el mismo rasgo produce salidas diferentes para distintos tipos.
Tu Book debe describirse como Book: {title} y tu Movie debe describirse como Film: {name}. ¡Observa cómo cada tipo cumple el mismo contrato, pero con su propio comportamiento!

En tu archivo principal, crea un libro y una película usando las dos entradas proporcionadas y, después, imprime sus descripciones en líneas separadas.

Tu salida debe seguir este formato:

Book: {title}
Film: {name}
Por ejemplo, con las entradas 1984 e Inception:

Book: 1984
Film: Inception
Recibirás dos entradas: el título de un libro y el nombre de una película.
