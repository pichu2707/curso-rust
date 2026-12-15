// TODO: Define un trait público llamado Notifiable
// El trait debería tener un método: notify(&self) -> String
// Este método debería tener una implementación DEFAULT
// that returns "You have a new notification!"
pub trait Notifiable {
    fn notify(&self) -> String {
        format!("You have a new notification!")
    }
}
