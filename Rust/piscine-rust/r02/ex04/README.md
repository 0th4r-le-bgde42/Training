# r02/ex04 : Temperature

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r02/ex04`

```rust
pub enum Temperature {
    Celsius(f64),
    Fahrenheit(f64),
    Kelvin(f64),
}

impl Temperature {
    pub fn to_celsius(&self) -> f64
}
```
`F -> C : (f - 32) * 5/9`, `K -> C : k - 273.15`.
