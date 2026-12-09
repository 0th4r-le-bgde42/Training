# r00/ex03 : collatz

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r00/ex03`

```rust
pub fn collatz(n: u64) -> u32
```
Suite de Collatz : si `n` est pair on le divise par 2, sinon on fait `3n + 1`. Renvoie le nombre d'étapes pour atteindre `1`.

`collatz(1)` renvoie `0`, `collatz(0)` renvoie `0` aussi (cas particulier).
