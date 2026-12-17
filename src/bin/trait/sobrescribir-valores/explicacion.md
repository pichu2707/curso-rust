¡Construyamos un sistema de notificaciones en el que distintos tipos de alertas puedan personalizar sus mensajes! Crearás un trait con una implementación predeterminada; después, harás que un tipo use la predeterminada mientras otro la sobrescribe con un comportamiento personalizado.

Organizarás tu código en tres archivos:

notifiable.rs: Define un trait público Notifiable con un método notify(&self) -> String que tenga una implementación predeterminada que devuelva "Alert: Something happened!".
alerts.rs: Crea dos estructuras públicas que implementen tu trait de forma diferente:
GenericAlert: una estructura unitaria que usa la notificación predeterminada (bloque impl vacío)
UrgentAlert: una estructura con un campo público message (String) que sobrescribe la implementación predeterminada para devolver "URGENT: {message}", donde {message} es su mensaje almacenado
main.rs: Reúne tus módulos y demuestra ambos comportamientos. Crea un GenericAlert y un UrgentAlert usando la entrada proporcionada; después, imprime sus notificaciones.
La idea clave es que GenericAlert obtiene un comportamiento gratuito de la implementación predeterminada, mientras que UrgentAlert proporciona su propia versión especializada al definir el método en su bloque impl.

Tu salida debe seguir este formato:

Alert: Something happened!
URGENT: {message}
Por ejemplo, con la entrada Server is down!:

Alert: Something happened!
URGENT: Server is down!
Recibirás una entrada: el mensaje de la alerta urgente.
