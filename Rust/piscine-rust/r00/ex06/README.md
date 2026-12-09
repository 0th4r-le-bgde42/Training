# r00/ex06 : fib

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r00/ex06`

```rust
pub fn fib(n: u32) -> u64      // itératif
pub fn fib_rec(n: u32) -> u64  // récursif
```
`fib(0) = 0`, `fib(1) = 1`. `fib` doit marcher jusqu'à `n = 90`.

Bonus (pas testé) : lance `fib_rec(40)` en `--release` et compare avec `fib(40)`. Qu'est-ce qui explose et pourquoi ?
