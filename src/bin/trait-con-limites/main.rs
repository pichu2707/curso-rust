
mod notification;

use notification::{Email, SMS, send_notification};

fn main() {
    // Lee las entradas
    let mut subject = String::new();
    std::io::stdin().read_line(&mut subject).expect("Failed to read line");
    let subject = subject.trim().to_string();
    
    let mut content = String::new();
    std::io::stdin().read_line(&mut content).expect("Failed to read line");
    let content = content.trim().to_string();
    
    // TODO: Crea una instancia de Email con el asunto
    let email = Email { subject };    
    // TODO: Crea una instancia de SMS con el contenido
    let sms = SMS { content };
    // TODO: Llama a send_notification con el correo electrónico
    send_notification(email);
    // TODO: Llama a send_notification con el SMS
    send_notification(sms);
}
