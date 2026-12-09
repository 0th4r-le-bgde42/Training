# r06/ex01 : Excerpt

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r06/ex01`

```rust
pub struct Excerpt<'a> { text: &'a str }

impl<'a> Excerpt<'a> {
    pub fn first_sentence(text: &'a str) -> Excerpt<'a>
    pub fn part(&self) -> &str
}
```
`first_sentence` garde le texte jusqu'au premier `.` **inclus** (tout le texte s'il n'y en a pas). `part` renvoie ce morceau. La struct ne possède rien : elle emprunte `text`.
