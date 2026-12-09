# r00/ex02 : is_prime

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r00/ex02`

```rust
pub fn is_prime(n: u64) -> bool
```
Renvoie `true` si `n` est premier. `0` et `1` ne le sont pas.

Les tests incluent `1_000_000_007` : un algorithme naïf en `O(n)` sera trop lent. Pense à t'arrêter à la racine carrée.
