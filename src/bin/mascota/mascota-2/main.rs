mod pet;

use pet::Pet;

fn main() {
    let mut name = String::new();

    std::io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");

    let name = name.trim().to_string();

    let mut input = String::new();

    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let hunger: u32 = input.trim().parse().expect("Invalid hunger");

    let mut pet = Pet::new(name);

    pet.set_hunger(hunger);
    pet.feed();

    println!("Hunger: {}", pet.hunger());
}
