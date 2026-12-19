// TODO: Implementa la función wrap_in_pair<T>
// - Recibe un único valor de tipo T
// - Devuelve una tupla (T, T) que contiene el valor dos veces
// - Pista: El tipo T debe implementar el trait Clone
// - Usa la sintaxis: pub fn wrap_in_pair<T: Clone>(value: T) -> ...
pub fn wrap_in_pair<T: Clone>(value: T) -> (T, T) {
    (value.clone(), value)
}
// TODO: Implementa la función swap<T, U>
// - Recibe dos valores de tipos potencialmente distintos T y U
// - Los devuelve en orden inverso como una tupla (U, T)
// - Pista: Usa dos parámetros de tipo genéricos
pub fn swap<T, U>(a: T, b: U) -> (U, T) {
    (b, a)
}
