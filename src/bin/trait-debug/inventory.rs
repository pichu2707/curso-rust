// TODO: Añade el atributo #[derive(Debug)] para hacer que la struct sea imprimible con {:?}

// TODO: Define una struct Item pública con:
// - name: String (pública)
// - quantity: u32 (pública)
#[derive(Debug)]
pub struct Item {
    pub name: String,
    pub quantity: u32,
}
