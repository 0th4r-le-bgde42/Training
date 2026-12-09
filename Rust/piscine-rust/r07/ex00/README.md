# r07/ex00 : List (Box)

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r07/ex00`

```rust
pub enum List { Cons(i32, Box<List>), Nil }

impl List {
    pub fn from_slice(v: &[i32]) -> List
    pub fn sum(&self) -> i32
    pub fn len(&self) -> usize
    pub fn push_front(self, x: i32) -> List
}
```
Liste chaînée. `from_slice(&[1, 2, 3])` donne `Cons(1, Cons(2, Cons(3, Nil)))`. Sans `Box`, le type aurait une taille infinie : regarde l'erreur du compilateur.
