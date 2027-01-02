
use std::fmt::Display;

// TODO: Define un trait público Inspectable con un método inspect
// El método inspect debe recibir &self y devolver un String

pub trait Inspectable {
    fn inspect(&self) -> String;
}
// TODO: Define una struct pública Gadget con campos públicos:
// - name: String
// - serial: u32

pub struct Gadget {
    pub name: String,
    pub serial: u32,
}

// TODO: Implementa Inspectable para Gadget
// El método inspect debe devolver "Inspecting: {name}"
impl Inspectable for Gadget {
    fn inspect(&self) -> String {
        format!("Inspecting: {}", self.name)
    }
}

// TODO: Implementa std::fmt::Display para Gadget
// Usa el formato "{name} (SN: {serial})"
impl Display for Gadget{
    fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (SN: {})", self.name, self.serial)
    }
}

// TODO: Crea una función genérica pública full_report<T>
// La función debe aceptar cualquier tipo T que implemente tanto Display como Inspectable
// Debe imprimir dos líneas:
// 1. El elemento usando el formateador {} (Display)
// 2. El resultado de llamar a inspect()
pub fn full_report<T: Display + Inspectable>(item: T) {
    println!("{}", item);
    println!("{}", item.inspect());
}
}
