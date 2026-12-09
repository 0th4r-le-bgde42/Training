# r01/ex04 : swap_in_place

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r01/ex04`

```rust
pub fn swap_in_place(v: &mut [i32], i: usize, j: usize) -> bool
```
Échange `v[i]` et `v[j]` et renvoie `true`. Si un indice est hors limites, ne touche à rien et renvoie `false`.

Interdit : `slice::swap`, `mem::swap`. Réfléchis à ce qu'il te faut pour ne pas emprunter deux fois `v` en mutable.
