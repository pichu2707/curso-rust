mod media;
mod playable;

use media::{Audio, Video};
use playable::Playable;

fn main() {
    // Leer entrada
    let mut audio_title = String::new();
    std::io::stdin()
        .read_line(&mut audio_title)
        .expect("Failed to read line");
    let audio_title = audio_title.trim().to_string();

    let mut video_title = String::new();
    std::io::stdin()
        .read_line(&mut video_title)
        .expect("Failed to read line");
    let video_title = video_title.trim().to_string();

    // TODO: Crea una instancia de Audio con audio_title
    let audio = Audio { title: audio_title };
    // TODO: Crea una instancia de Video con video_title
    let video = Video { title: video_title };
    // TODO: Llama a play() en ambas instancias

    audio.play();
    video.play();
}
