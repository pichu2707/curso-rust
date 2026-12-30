// TODO: Define un trait público llamado Notify
// Debe tener un método llamado message que reciba &self y devuelva un String
pub trait Notify {
    fn message(&self) -> String
}


// TODO: Define un struct público Email con un campo público 'subject' de tipo String
pub struct Email {
   pub subject: String,
}

// TODO: Implementa el trait Notify para Email
// El método message debe devolver "Email: {subject}"
impl Notify for Email {
    fn message(&self) -> String {
        format!("Email: {}", self.subject)
    }
}

// TODO: Define un struct público SMS con un campo público 'content' de tipo String
pub struct SMS {
    pub content: String,
}

// TODO: Implementa el trait Notify para SMS
// El método message debe devolver "SMS: {content}"

impl Notify for SMS {
    fn message(&self) -> String {
        format!("SMS: {}", self.content)
    }
}

// TODO: Crea una función genérica pública llamada send_notification
// Debe aceptar cualquier tipo T que implemente el trait Notify
// La función debe imprimir el resultado de llamar a message() en el elemento
pub fn send_notification<T: Notify>(item: T) {
    println!("{}", item.message());
}
