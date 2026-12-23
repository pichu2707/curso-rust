use crate::playable::Playable;

// TODO: Define una struct pública Audio con un campo público title (String)
pub struct Audio {
    pub title: String,
}
// TODO: Implementa el trait Playable para Audio
// The play method should print: Playing audio: {title}
impl Playable for Audio {
    fn play(&self) {
        println!("Playing audio: {}", self.title)
    }
}
// TODO: Define una struct pública Video con un campo público title (String)
pub struct Video {
    pub title: String,
}
// TODO: Implementa el trait Playable para Video
// The play method should print: Playing video: {title}
impl Playable for Video {
    fn play(&self) {
        println!("Playing video: {}", self.title)
    }
}
