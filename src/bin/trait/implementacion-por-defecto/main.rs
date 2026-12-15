mod alerts;
mod notifiable;

use alerts::{EmailAlert, SystemAlert};
use notifiable::Notifiable;

fn main() {
    // TODO: Crea una instancia de EmailAlert
    let email = EmailAlert;
    // TODO: Crea una instancia de SystemAlert
    let system = SystemAlert;
    // TODO: Print the notification from EmailAlert
    println!("{}", email.notify());
    // TODO: Print the notification from SystemAlert
    println!("{}", system.notify());
}
