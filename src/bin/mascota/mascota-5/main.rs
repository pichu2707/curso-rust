mod pet;

use pet::Pet;

fn main() {
    // Leer nombre
    let mut name = String::new();

    std::io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");

    let name = name.trim().to_string();

    // Leer energía
    let mut energy_input = String::new();

    std::io::stdin()
        .read_line(&mut energy_input)
        .expect("Failed to read line");

    let energy: u32 = energy_input.trim().parse().expect("Invalid energy");

    // Leer hambre
    let mut hunger_input = String::new();

    std::io::stdin()
        .read_line(&mut hunger_input)
        .expect("Failed to read line");

    let hunger: u32 = hunger_input.trim().parse().expect("Invalid hunger");

    // Crear mascota
    let mut pet = Pet::new(name);

    // Establecer valores iniciales
    pet.set_energy(energy);
    pet.set_hunger(hunger);

    // Mostrar informe de estado
    pet.status();
}
mod pet;

use pet::Pet;

fn main() {
    // Leer nombre
    let mut name = String::new();

    std::io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");

    let name = name.trim().to_string();

    // Leer energía
    let mut energy_input = String::new();

    std::io::stdin()
        .read_line(&mut energy_input)
        .expect("Failed to read line");

    let energy: u32 = energy_input.trim().parse().expect("Invalid energy");

    // Leer hambre
    let mut hunger_input = String::new();

    std::io::stdin()
        .read_line(&mut hunger_input)
        .expect("Failed to read line");

    let hunger: u32 = hunger_input.trim().parse().expect("Invalid hunger");

    // Crear mascota
    let mut pet = Pet::new(name);

    // Establecer valores iniciales
    pet.set_energy(energy);
    pet.set_hunger(hunger);

    // Mostrar informe de estado
    pet.status();

    // Jugar dos veces
    pet.play();
    pet.play();

    // Alimentar una vez
    pet.feed();

    // Mostrar separador
    println!("--- After Activities ---");

    // Mostrar estado final
    pet.status();
}
