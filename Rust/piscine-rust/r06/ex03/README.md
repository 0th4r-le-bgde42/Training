# r06/ex03 : pick

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r06/ex03`

```rust
pub fn pick<'a>(items: &'a [String], prefix: &str) -> Option<&'a String>
```
Premier élément de `items` qui commence par `prefix`. Le résultat emprunte `items`, **pas** `prefix` : deux lifetimes différentes (le test libère `prefix` avant d'utiliser le résultat).
