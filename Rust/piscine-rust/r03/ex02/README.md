# r03/ex02 : eval

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r03/ex02`

```rust
pub enum MathError { DivByZero, Overflow, UnknownOp(char) }

pub fn eval(a: i64, op: char, b: i64) -> Result<i64, MathError>
```
Opérateurs : `+ - * /`. Tout dépassement (y compris `i64::MIN / -1`) donne `Overflow`, la division par zéro `DivByZero`, tout autre caractère `UnknownOp(op)`. Utilise les méthodes `checked_*`.
