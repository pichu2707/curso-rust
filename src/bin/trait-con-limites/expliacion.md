¡Construyamos un sistema de notificaciones que use límites de traits para garantizar que solo se puedan enviar mensajes con el formato adecuado! Crearás una función genérica que acepte cualquier tipo que implemente un trait específico, y así demostrarás cómo los límites de traits restringen los parámetros genéricos.

Organizarás tu código en dos archivos:

notification.rs: Define un trait público Notify con un método llamado message que recibe &self y devuelve un String. Luego, crea dos structs públicos que implementen este trait:
Email: con un campo público subject (String). Su método message debe devolver Email: {subject}
SMS: con un campo público content (String). Su método message debe devolver SMS: {content}
Por último, crea una función genérica pública llamada send_notification que acepte cualquier tipo T que implemente el trait Notify. Esta función debe imprimir el resultado de llamar a message() en el elemento.
main.rs: Incluye el módulo de notificaciones y usa las entradas proporcionadas para crear una instancia de Email y otra de SMS. Llama a send_notification con cada una para demostrar que tu función genérica funciona con cualquier tipo que implemente Notify.
La idea clave es que send_notification no conoce el tipo concreto que recibe. Solo sabe que el tipo puede generar un mensaje. El límite de trait T: Notify garantiza esta capacidad.

Tu salida debe mostrar el envío de ambas notificaciones:

Email: {subject}
SMS: {content}
Por ejemplo, con las entradas Meeting Tomorrow y On my way!:

Email: Meeting Tomorrow
SMS: On my way!
Recibirás dos entradas: el asunto del correo electrónico y el contenido del SMS.
