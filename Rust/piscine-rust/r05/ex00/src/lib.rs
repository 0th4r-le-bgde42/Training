pub trait Animal {
    fn name(&self) -> String;
    fn sound(&self) -> String;
    fn speak(&self) -> String;
    // TODO: ajoute `speak` avec une implémentation par défaut
}

pub struct Dog;
pub struct Cat;
pub struct Parrot {
    pub phrase: String,
}

// TODO: impl Animal for Dog, Cat, Parrot
impl Animal for Dog {
    fn name(&self) -> String {
        "Dog".to_string()
    }
    fn sound(&self) -> String {
        "Woof".to_string()
    }
    fn speak(&self) -> String {
        format!("{} says {}", self.name(), self.sound())
    }
}

impl Animal for Cat {
    fn name(&self) -> String {
        "Cat".to_string()
    }
    fn sound(&self) -> String {
        "Meow".to_string()
    }
    fn speak(&self) -> String {
        format!("{} says {}", self.name(), self.sound())
    }
}

impl Animal for Parrot {
    fn name(&self) -> String {
        "Parrot".to_string()
    }
    fn sound(&self) -> String {
        self.phrase.to_string()
    }
    fn speak(&self) -> String {
        format!("{} says {}", self.name(), self.sound())
    }
}
