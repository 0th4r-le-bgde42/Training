# r07/ex04 : Stack<T>

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r07/ex04`

```rust
pub struct Stack<T> { /* ... */ }

impl<T> Stack<T> {
    pub fn new() -> Self
    pub fn push(&mut self, item: T)
    pub fn pop(&mut self) -> Option<T>
    pub fn peek(&self) -> Option<&T>
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
}
```
Une pile générique. Interdit : exposer le `Vec` interne.
