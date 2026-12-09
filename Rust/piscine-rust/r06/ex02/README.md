# r06/ex02 : Parser

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r06/ex02`

```rust
pub struct Parser<'a> { input: &'a str }

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Parser<'a>
    pub fn next_token(&mut self) -> Option<&'a str>
}
```
`next_token` renvoie le prochain mot (séparateur : espaces blancs) ou `None` à la fin.

Le type de retour est `&'a str` et **pas** lié à `&mut self` : les tokens doivent pouvoir survivre au `Parser` (le test le vérifie).
