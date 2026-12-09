# r03/ex01 : safe_div

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r03/ex01`

```rust
pub fn safe_div(a: i32, b: i32) -> Result<i32, String>
```
- `b == 0` : `Err("division by zero".to_string())`
- `i32::MIN / -1` (dépassement) : `Err("overflow".to_string())`
- sinon `Ok(a / b)`

Regarde du côté de `checked_div`.
