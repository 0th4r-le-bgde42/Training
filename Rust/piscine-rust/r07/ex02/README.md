# r07/ex02 : Account (RefCell)

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r07/ex02`

```rust
pub struct Account { balance: RefCell<i64> }

impl Account {
    pub fn new(initial: i64) -> Self
    pub fn balance(&self) -> i64
    pub fn deposit(&self, n: i64)
    pub fn withdraw(&self, n: i64) -> Result<(), String>
}
```
Toutes les méthodes prennent `&self` (mutabilité intérieure). `withdraw` renvoie `Err("insufficient funds".to_string())` si le solde est insuffisant et ne modifie rien.
