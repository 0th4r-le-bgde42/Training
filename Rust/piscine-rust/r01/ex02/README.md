# r01/ex02 : consume_len

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r01/ex02`

```rust
pub fn consume_len(s: String) -> (String, usize)
```
Prend possession de `s` et la rend avec sa longueur **en octets**. C'est le "pattern" qu'on fait avant de comprendre les emprunts : à la fin, tu verras pourquoi on préfère `&str`.
