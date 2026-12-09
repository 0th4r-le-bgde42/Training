# r07/ex01 : Rc

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r07/ex01`

```rust
pub fn share(s: &Rc<String>) -> Rc<String>
pub fn count(s: &Rc<String>) -> usize
pub fn clones(s: &Rc<String>, n: usize) -> Vec<Rc<String>>
```
- `share` renvoie un nouveau pointeur vers la **même** chaîne (pas de copie de la `String`)
- `count` renvoie le nombre de pointeurs forts
- `clones` renvoie `n` pointeurs vers la même chaîne
