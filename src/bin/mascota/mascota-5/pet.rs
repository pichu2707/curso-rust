pub struct Pet {
    name: String,
    energy: u32,
    hunger: u32,
}

impl Pet {
    pub fn new(name: String) -> Self {
        Self {
            name,
            energy: 100,
            hunger: 0,
        }
    }

    // Getters
    pub fn name(&self) -> &String {
        &self.name
    }

    pub fn hunger(&self) -> u32 {
        self.hunger
    }

    pub fn energy(&self) -> u32 {
        self.energy
    }

    // Setters
    pub fn set_hunger(&mut self, hunger: u32) {
        self.hunger = hunger;
    }

    pub fn set_energy(&mut self, energy: u32) {
        self.energy = energy;
    }

    // Alimentar
    pub fn feed(&mut self) {
        self.hunger = self.hunger.saturating_sub(30);

        println!("{} enjoyed the meal!", self.name);
    }

    // Jugar
    pub fn play(&mut self) {
        self.energy = self.energy.saturating_sub(20);
        self.hunger = self.hunger.saturating_add(15).min(100);

        println!("{} had fun playing!", self.name);
    }

    // Informe de estado
    pub fn status(&self) {
        let mood = if self.energy >= 50 && self.hunger <= 50 {
            "happy"
        } else {
            "tired"
        };

        println!("--- Status Report ---");
        println!("Name: {}", self.name);
        println!("Energy: {}", self.energy);
        println!("Hunger: {}", self.hunger);
        println!("Mood: {}", mood);
    }
}
