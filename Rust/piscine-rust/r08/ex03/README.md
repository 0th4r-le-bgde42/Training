# r08/ex03 : word_count_parallel

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r08/ex03`

```rust
pub fn word_count_parallel(texts: Vec<String>) -> HashMap<String, usize>
```
Un thread par texte compte les mots (minuscules, séparés par des espaces blancs). Le thread principal fusionne les résultats. Même sémantique que `r04/ex00`.
