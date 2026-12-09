# r02/ex00 : Rectangle

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r02/ex00`

```rust
pub struct Rectangle { pub width: u32, pub height: u32 }

impl Rectangle {
    pub fn new(width: u32, height: u32) -> Self
    pub fn area(&self) -> u32
    pub fn perimeter(&self) -> u32
    pub fn is_square(&self) -> bool
    pub fn can_hold(&self, other: &Rectangle) -> bool
}
```
`can_hold` : `true` si `self` est **strictement** plus large **et** plus haut que `other`.
