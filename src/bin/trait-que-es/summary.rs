// TODO: Define un trait público llamado Summarizable
// El trait debería tener una única firma de método:
// - summarize(&self) -> String
// Recuerda: En una definición de trait, solo declaras la firma del método
// con un punto y coma, ¡sin cuerpo!
trait Summarizable {
    fn summarize(&self) -> String;
}
