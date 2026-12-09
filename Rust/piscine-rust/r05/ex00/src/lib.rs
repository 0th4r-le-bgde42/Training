#![allow(unused_variables, unused_imports, dead_code)] // SUPPRIME CETTE LIGNE avant de rendre (check.sh la refuse)

pub trait Animal {
    fn name(&self) -> String;
    fn sound(&self) -> String;
    // TODO: ajoute `speak` avec une implémentation par défaut
}

pub struct Dog;
pub struct Cat;
pub struct Parrot {
    pub phrase: String,
}

// TODO: impl Animal for Dog, Cat, Parrot
