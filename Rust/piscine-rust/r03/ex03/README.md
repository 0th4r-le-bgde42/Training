# r03/ex03 : sum_strs

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r03/ex03`

```rust
pub fn sum_strs(v: &[&str]) -> Result<i32, std::num::ParseIntError>
```
Additionne les entiers contenus dans `v`. Dès qu'un élément n'est pas un `i32` valide, renvoie l'erreur. **Utilise l'opérateur `?`** (pas de `match` sur chaque parse).
