mod alerts;
mod notifiable;

use alerts::{GenericAlert, UrgentAlert};
use notifiable::Notifiable;

fn main() {
    // Lee la entrada para el mensaje de la alerta urgente
    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let message = input.trim().to_string();

    // TODO: Crea una instancia de GenericAlert
    let generic_alert = GenericAlert;
    // TODO: Crea una instancia de UrgentAlert con el mensaje de entrada
    let urgent_alert = UrgentAlert { message: message };
    // TODO: Imprime la notificación de GenericAlert
    println!("{}", generic_alert.notify());
    // TODO: Imprime la notificación de UrgentAlert
    println!("{}", urgent_alert.notify());
}
