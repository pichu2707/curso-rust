use crate::processor::TextProcessor;

// TODO: Crea una unit struct pública SimpleProcessor
// Implementa TextProcessor para SimpleProcessor:
// - repeat: une el texto con espacios (p. ej., "Hi Hi Hi")
// - truncate: simplemente corta en max_len

pub struct SimpleProcessor;

impl TextProcessor for SimpleProcessor {
    // TODO: Crea una unit struct pública FancyProcessor
    // Implementa TextProcessor para FancyProcessor:
    // - repeat: une el texto con " * " (p. ej., "Hi * Hi * Hi")
    // - truncate: corta en max_len y añade "..." si el texto fue acortado

    // TODO: Implementa el método repeat
    fn repeat(&self, text: &str, times: u32) -> String {
        vec![text; times as usize].join(" ")
    }
    // TODO: Implementa el método truncate
    fn truncate(&self, text: &str, max_len: usize) -> String {
        text.chars().take(max_len).collect()
    }
}

pub struct FancyProcessor;

impl TextProcessor for FancyProcessor {
    // TODO: Implementa el método repeat
    fn repeat(&self, text: &str, times: u32) -> String {
        vec![text; times as usize].join(" * ")
    }
    // TODO: Implementa el método truncate
    fn truncate(&self, text: &str, max_len: usize) -> String {
        if text.chars().count() > max_len {
            let truncated: String = text.chars().take(max_len).collect();

            format!("{}...", truncated)
        } else {
            text.to_string()
        }
    }
}
