# r02/ex02 : stack machine

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r02/ex02`

```rust
pub enum Command { Push(i32), Pop, Add, Dup }

pub fn run(cmds: &[Command]) -> Vec<i32>
```
Machine à pile. Pars d'une pile vide et exécute les commandes dans l'ordre. À la fin, renvoie la pile (le sommet est le dernier élément).

- `Push(n)` empile `n`
- `Pop` dépile (ignoré si la pile est vide)
- `Add` dépile deux valeurs et empile leur somme (ignoré si la pile a moins de 2 éléments)
- `Dup` duplique le sommet (ignoré si la pile est vide)
