# r05/ex00 : Animal

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r05/ex00`

```rust
pub trait Animal {
    fn name(&self) -> String;
    fn sound(&self) -> String;
    fn speak(&self) -> String   // à ajouter, avec implémentation PAR DÉFAUT
}
```
`speak` renvoie `"<name> says <sound>"`.

Implémente `Animal` pour :
- `Dog` : nom `"Dog"`, son `"Woof"`
- `Cat` : nom `"Cat"`, son `"Meow"`
- `Parrot { phrase }` : nom `"Parrot"`, son = `phrase`

`speak` ne doit être écrite **qu'une seule fois**.
