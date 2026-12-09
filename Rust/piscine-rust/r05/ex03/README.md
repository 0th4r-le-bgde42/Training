# r05/ex03 : Countdown

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r05/ex03`

```rust
pub struct Countdown(pub u32);
```
Implémente `Iterator<Item = u32>` : `Countdown(3)` produit `3, 2, 1` puis s'arrête. `Countdown(0)` ne produit rien.
Tu obtiens `map`, `filter`, `sum`, `collect`... gratuitement une fois `next` écrit.
