¡Te damos la bienvenida al proyecto Mascota Virtual! Durante las próximas lecciones, crearás una simulación completa de una mascota que reúne todo lo que has aprendido sobre las estructuras, los métodos, los módulos y la encapsulación.

¡Comencemos a crear tu Mascota Virtual! En este primer paso, configurarás los cimientos creando una estructura Pet en su propio módulo con una encapsulación adecuada.

Organizarás tu código en dos archivos:

pet.rs: Define tu estructura Pet con tres campos privados: name (String), energy (u32) y hunger (u32). Implementa una función asociada pública new que reciba un nombre y cree una mascota con energy establecido en 100 y hunger establecido en 0. Añade también un método getter público name que devuelva una referencia al nombre de la mascota.
main.rs: Declara el módulo pet e incorpora Pet al ámbito. Lee un nombre de la entrada, crea una mascota nueva con ese nombre e imprime un mensaje de bienvenida.
Tu mensaje de bienvenida debe seguir este formato:

Welcome, {name}!
Por ejemplo, si la entrada es Buddy, la salida debería ser:

Welcome, Buddy!
Recuerda que la estructura debe ser pública para poder usarse desde main.rs, pero los campos deben permanecer privados: solo se podrá acceder a ellos mediante los métodos que proporciones.

## Desafio 2

¡Ahora que tu mascota existe, es hora de darle la capacidad de comer! En este paso, agregarás un método feed que te permitirá cuidar del hambre de tu mascota.

Basándote en tu módulo pet.rs existente, agrega un método feed que disminuya el nivel de hambre de la mascota. Al ser alimentada, el hambre de la mascota debe disminuir en 30, pero nunca debe bajar de 0. Después de alimentar, el método debe imprimir un mensaje que muestre que la mascota disfrutó su comida.

También necesitarás un método getter hunger para que puedas verificar el nivel de hambre de la mascota desde fuera del módulo.

En main.rs, leerás el nombre de la mascota y un valor de hambre inicial. Crea tu mascota, establece su hambre inicial, aliméntala una vez y luego muestra el nivel de hambre actualizado.

La salida debe seguir este formato:

{name} enjoyed the meal!
Hunger: {hunger_level}
Por ejemplo, si la entrada es:

Buddy
50
La salida debe ser:

Buddy enjoyed the meal!
Hunger: 20
Y si el hambre comienza en 20, alimentarla la llevaría a 0 (no negativo):

Buddy enjoyed the meal!
Hunger: 0
Necesitarás agregar un método set_hunger para inicializar el hambre con fines de prueba, ya que el constructor new establece el hambre en 0 por defecto.

## Desafio 3

Tu mascota está alimentada y feliz: ¡ahora vamos a darle algo de ejercicio! En este paso, añadirás un método play que te permitirá interactuar con tu compañero virtual.

Jugar con tu mascota debería costarle energía, pero también hacer que tenga más hambre. Cuando tu mascota juega, su energy disminuye en 20 y su hunger aumenta en 15. Sin embargo, la energía nunca debería bajar de 0, y el hambre nunca debería superar 100.

También necesitarás un método getter energy para comprobar lo cansada que está tu mascota después de jugar.

En tu main.rs, lee el nombre de la mascota junto con los valores iniciales de energía y hambre. Después de configurar tu mascota, llama a play una vez y muestra los niveles de energía y hambre.

El método play debería imprimir un mensaje que muestre que tu mascota se divirtió:

{name} had fun playing!
Después, tu archivo principal debería mostrar las estadísticas:

Energy: {energy_level}
Hunger: {hunger_level}
Por ejemplo, si la entrada es:

Buddy
50
30
La salida debería ser:

Buddy had fun playing!
Energy: 30
Hunger: 45
Si la energía comienza en 10, jugar la dejaría en 0 (no en un valor negativo). Si el hambre comienza en 90, jugar la limitaría a 100.

Deberás añadir un método set_energy junto al método set_hunger existente para inicializar ambos valores para las pruebas.

## Desafio 4

¡Tu mascota virtual avanza muy bien! Ahora vamos a darle la capacidad de informar sobre cómo se siente. En este paso, añadirás un método status que proporciona una descripción completa del estado actual de tu mascota.

El informe de estado debe describir la condición de tu mascota según sus niveles de energía y hambre. Tu mascota puede estar de distintos ánimos dependiendo de lo bien que la hayas cuidado:

Si la energía es 50 o superior Y el hambre es 50 o inferior, tu mascota está feliz
De lo contrario, tu mascota está cansada
Añade un método status a tu Pet que reciba &self e imprima un informe de estado completo que muestre el nombre, la energía, el hambre y el estado de ánimo de la mascota.

El informe de estado debe seguir este formato exacto:

--- Status Report ---
Name: {name}
Energy: {energy}
Hunger: {hunger}
Mood: {mood}
En tu main.rs, lee el nombre, la energía y los valores de hambre de la mascota, configura tu mascota con esos valores y, después, llama al método status para mostrar el informe.

Por ejemplo, si la entrada es:

Buddy
70
30
La salida debe ser:

--- Status Report ---
Name: Buddy
Energy: 70
Hunger: 30
Mood: happy
Y si la entrada es:

Max
40
60
La salida debe ser:

--- Status Report ---
Name: Max
Energy: 40
Hunger: 60
Mood: tired
¡Este método te ofrece una forma rápida de comprobar el bienestar de tu mascota en cualquier momento!

## Desafio 5

¡Felicidades por construir tu mascota virtual! En este último paso, reúnes todo simulando una sesión completa de interacción con tu mascota, para que cada método que escribiste funcione junto a los demás.

Tu módulo pet.rs se te proporciona completo: new, los getters, set_energy, set_hunger, feed, play y status. Solo escribirás main.rs.

Recibirás tres entradas, las mismas tres que en los pasos anteriores:

El nombre de la mascota
La energía con la que comienza la mascota
El hambre con la que comienza la mascota
En main.rs, realiza esta secuencia:

Crea la mascota con el nombre indicado y después establece su energía y hambre a partir de la entrada
Muestra el informe de estado
Juega con tu mascota dos veces
Alimenta a tu mascota una vez
Imprime la línea separadora --- After Activities ---
Vuelve a mostrar el informe de estado
Recuerda cómo cambian las estadísticas: jugar cuesta 20 de energía y añade 15 de hambre, alimentar resta 30 al hambre, la energía nunca baja de 0 y el hambre nunca sube de 100. El estado de ánimo es happy cuando la energía es 50 o más y el hambre es 50 o menos, y es tired en cualquier otro caso, por lo que una mascota puede comenzar feliz y terminar la sesión cansada.

Por ejemplo, con las entradas Luna, 50 y 50:

--- Status Report ---
Name: Luna
Energy: 50
Hunger: 50
Mood: happy
Luna had fun playing!
Luna had fun playing!
Luna enjoyed the meal!
--- After Activities ---
--- Status Report ---
Name: Luna
Energy: 10
Hunger: 50
Mood: tired
Este último desafío muestra el sistema completo de mascota virtual que has construido: un módulo con campos privados, getters, setters y métodos que funcionan juntos como una sesión interactiva.
