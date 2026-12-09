# r03/ex04 : parse_age

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r03/ex04`

```rust
pub enum AgeError { NotANumber(ParseIntError), OutOfRange(u32) }

pub fn parse_age(s: &str) -> Result<u8, AgeError>
```
- `s` doit être un `u32` valide, sinon `NotANumber`
- l'âge doit être entre 0 et 150 inclus, sinon `OutOfRange(n)`

À implémenter sur `AgeError` :
- `Display` : `"not a number"` ou `"age out of range: 200"`
- `From<ParseIntError>` (pour utiliser `?`)
- `std::error::Error`
