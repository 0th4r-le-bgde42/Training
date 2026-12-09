# r08/ex02 : counter

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r08/ex02`

```rust
pub fn counter(n_threads: usize, incr: usize) -> usize
```
Un compteur partagé dans un `Arc<Mutex<usize>>`. Lance `n_threads` threads qui incrémentent chacun `incr` fois (un `lock` par incrément). Renvoie la valeur finale (`n_threads * incr`).
