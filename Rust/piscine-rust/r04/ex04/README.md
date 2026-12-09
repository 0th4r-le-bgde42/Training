# r04/ex04 : top_n

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r04/ex04`

```rust
pub fn top_n(v: &[i32], n: usize) -> Vec<i32>
```
Les `n` plus grandes valeurs de `v`, par ordre décroissant (doublons conservés). Si `n > v.len()`, renvoie tout, trié.
