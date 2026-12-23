¡Construyamos un sistema sencillo de reproducción multimedia que demuestre cómo diferentes tipos de medios pueden compartir una interfaz común mediante traits!

Organizarás tu código en tres archivos:

playable.rs: Define un trait público Playable con un método play(&self) que imprime un resultado cuando se llama. Este trait representa la capacidad compartida que tendrán todos los tipos de medios.
media.rs: Crea dos structs públicos que implementen tu trait:
Audio: con un campo público title (String) que imprime Playing audio: {title} al reproducirse
Video: con un campo público title (String) que imprime Playing video: {title} al reproducirse
main.rs: Reúne tus módulos y crea instancias de ambos tipos de medios usando las entradas proporcionadas. Llama al método play en cada uno para demostrar cómo el mismo trait produce resultados diferentes según el tipo de medio.
Tu resultado debe seguir este formato:

Playing audio: {audio_title}
Playing video: {video_title}
Por ejemplo, con las entradas Bohemian Rhapsody y The Matrix:

Playing audio: Bohemian Rhapsody
Playing video: The Matrix
Recibirás dos entradas: un título de audio y un título de video.
