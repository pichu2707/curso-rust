// TODO: Define un trait público Notifiable
// El trait debería tener un método notify(&self) -> String
// with a default implementation that returns "Alert: Something happened!"

pub trait Notifiable {
    fn notify(&self) -> String {
        format!("Alert: Something happened!")
    }
}
