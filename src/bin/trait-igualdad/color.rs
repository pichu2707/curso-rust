// TODO: Deriva los traits PartialEq y Eq para el struct Color
// Esto permitirá comparar dos instancias de Color usando ==

// TODO: Define un struct Color público con tres campos públicos:
// - red: u8
// - green: u8
// - blue: u8

#[derive(PartialEq, Eq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}
