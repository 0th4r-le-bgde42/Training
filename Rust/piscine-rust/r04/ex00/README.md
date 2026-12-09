# r04/ex00 : word_count

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r04/ex00`

```rust
pub fn word_count(s: &str) -> HashMap<String, usize>
```
Compte les occurrences de chaque mot (séparés par des espaces blancs), sans tenir compte de la casse (clés en minuscules). Regarde `entry().or_insert()`.
