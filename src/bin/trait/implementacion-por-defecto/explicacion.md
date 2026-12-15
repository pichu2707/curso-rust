¡Exploremos el poder de las implementaciones predeterminadas creando un sistema de notificaciones! Crearás un trait que proporciona un comportamiento estándar desde el principio, para que los tipos puedan optar por él sin escribir código repetitivo.

Organizarás tu código en tres archivos:

notifiable.rs: Define un trait público Notifiable con un método notify(&self) -> String que tiene una implementación predeterminada. La implementación predeterminada debe devolver "You have a new notification!". Cualquier tipo que implemente este trait recibirá automáticamente este comportamiento sin necesidad de escribir nada en su bloque impl.
alerts.rs: Crea dos estructuras unitarias públicas sencillas que implementen tu trait:
EmailAlert: implementa Notifiable con un bloque impl vacío (usa la implementación predeterminada)
SystemAlert: también implementa Notifiable con un bloque impl vacío (usa la implementación predeterminada)
Ambas estructuras obtendrán automáticamente el mensaje de notificación predeterminado sin que escribas ningún cuerpo de método.
main.rs: Reúne tus módulos y demuestra cómo ambos tipos de alerta comparten el mismo comportamiento predeterminado. Crea instancias de ambas estructuras y llama a sus métodos notify.
En tu archivo principal, crea un EmailAlert y un SystemAlert, y después imprime sus notificaciones en líneas separadas.

Tu salida debe ser:

You have a new notification!
You have a new notification!
Observa cómo ambos tipos producen una salida idéntica: ¡esa es la belleza de las implementaciones predeterminadas! Ninguna de las dos estructuras necesitó escribir código para el método notify, pero ambas tienen un comportamiento de notificación completamente funcional. En la próxima lección, aprenderás a sobrescribir estas implementaciones predeterminadas cuando un tipo necesite un comportamiento personalizado.
