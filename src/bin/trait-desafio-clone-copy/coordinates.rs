// TODO: Definir la struct GridPoint
// - Debe tener campos públicos: x (i32) e y (i32)
// - Derivar Copy, Clone (y Debug si es necesario)
// Como solo contiene tipos primitivos, puede implementar Copy
#[derive(Clone, Copy)]
pub struct GridPoint {
    pub x: i32,
    pub y: i32,
}

// TODO: Definir la struct NamedLocation
// - Debe tener campos públicos: name (String), x (i32), y (i32)
// - Derivar Clone (y Debug si es necesario)
// Note: No se puede derivar Copy porque String no implementa Copy
#[derive(Clone)]
pub struct NamedLocation {
    pub name: String,
    pub x: i32,
    pub y: i32,
}
