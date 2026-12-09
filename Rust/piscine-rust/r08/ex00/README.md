# r08/ex00 : parallel_sum

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r08/ex00`

```rust
pub fn parallel_sum(v: Vec<u64>, n_threads: usize) -> u64
```
Découpe `v` en au plus `n_threads` morceaux, somme chaque morceau dans son propre thread, puis additionne les résultats. `n_threads >= 1`, mais peut être plus grand que `v.len()`, et `v` peut être vide.
