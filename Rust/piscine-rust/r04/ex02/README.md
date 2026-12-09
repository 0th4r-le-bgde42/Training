# r04/ex02 : group_by_len

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r04/ex02`

```rust
pub fn group_by_len(words: &[&str]) -> BTreeMap<usize, Vec<String>>
```
Regroupe les mots par longueur (en octets). Dans chaque groupe, garde l'ordre d'apparition.
