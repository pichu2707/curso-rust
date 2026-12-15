use crate::notifiable::Notifiable;

// TODO: Define una struct unitaria pública llamada EmailAlert
pub struct EmailAlert;
// TODO: Define una struct unitaria pública llamada SystemAlert
pub struct SystemAlert;
// TODO: Implementa Notifiable para EmailAlert con un bloque impl vacío
// (Esto usará la implementación por defecto)
impl Notifiable for EmailAlert {}
// TODO: Implementa Notifiable para SystemAlert con un bloque impl vacío
// (Esto usará la implementación por defecto)
impl Notifiable for SystemAlert {}
