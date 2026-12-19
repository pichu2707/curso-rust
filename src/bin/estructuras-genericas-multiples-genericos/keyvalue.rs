// TODO: Define una struct genérica pública KeyValue<K, V>
// con dos campos privados: key de tipo K y value de tipo V

pub struct KeyValue<K, V> {
    key: K,
    value: V,
}
// TODO: Implementa métodos para KeyValue<K, V>:
// - new: función asociada que crea un KeyValue a partir de un key y un value
// - key: método que devuelve una referencia a la key
// - value: método que devuelve una referencia al value
// - set_value: método que reemplaza el value actual con uno nuevo

impl<K, V> KeyValue<K, V> {
    pub fn new(key: K, value: V) -> Self {
        Self { key, value }
    }
    pub fn key(&self) -> &K {
        &self.key
    }

    pub fn value(&self) -> &V {
        &self.value
    }

    pub fn set_value(&mut self, value: V) {
        self.value = value;
    }
}
