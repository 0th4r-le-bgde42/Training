# r03/ex00 : parse_positive

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r03/ex00`

```rust
pub fn parse_positive(s: &str) -> Option<u32>
```
`Some(n)` si `s` est exactement un entier strictement positif (pas d'espaces autour), sinon `None`.
