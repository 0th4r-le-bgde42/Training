# r05/ex04 : closures

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r05/ex04`

```rust
pub fn apply_n<F: Fn(i32) -> i32>(f: F, n: usize, x: i32) -> i32
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32
```
- `apply_n(f, n, x)` applique `f` `n` fois à `x` (`n = 0` renvoie `x`)
- `make_adder(n)` renvoie une closure qui ajoute `n` à son argument (pense à `move`)
