# r01/ex05 : split_halves

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r01/ex05`

```rust
pub fn split_halves(v: &[i32]) -> (&[i32], &[i32])
```
Coupe `v` en deux tranches : la première de longueur `len / 2`, la seconde avec le reste. Aucune copie.
