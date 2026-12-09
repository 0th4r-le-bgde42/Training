# r00/ex05 : min_max

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r00/ex05`

```rust
pub fn min_max(arr: &[i32]) -> Option<(i32, i32)>
```
Renvoie `Some((min, max))`, ou `None` si le tableau est vide.

Interdit : `iter().min()`, `iter().max()` et `sort`. Une boucle, c'est très bien.
