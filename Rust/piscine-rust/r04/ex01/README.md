# r04/ex01 : dedup_sorted

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r04/ex01`

```rust
pub fn dedup_sorted(v: Vec<i32>) -> Vec<i32>
```
Renvoie les valeurs uniques de `v`, triées par ordre croissant. Passe par un `HashSet` ou un `BTreeSet`, pas par `Vec::dedup`.
