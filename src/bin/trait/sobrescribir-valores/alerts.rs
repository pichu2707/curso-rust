use crate::notifiable::Notifiable;

// TODO: Define una unit struct pública GenericAlert
// Debe implementar Notifiable con un bloque impl vacío (usar el predeterminado)
pub struct GenericAlert;
impl Notifiable for GenericAlert {}

// TODO: Define una struct pública UrgentAlert con un campo message público (String)
// Debe implementar Notifiable y sobrescribir el método notify
// para devolver "URGENT: {message}" donde {message} es el mensaje almacenado

pub struct UrgentAlert {
    pub message: String,
}

impl Notifiable for UrgentAlert {
    fn notify(&self) -> String {
        format!("URGENT: {}", self.message)
    }
}
