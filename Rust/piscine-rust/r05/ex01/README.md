# r05/ex01 : largest

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r05/ex01`

```rust
pub fn largest<T: PartialOrd + Copy>(v: &[T]) -> Option<T>
```
Le plus grand élément de `v`, ou `None` si vide. Doit marcher pour `i32`, `f64`, `char`...
