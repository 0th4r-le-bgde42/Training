# r02/ex01 : Shape

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r02/ex01`

```rust
pub enum Shape {
    Circle(f64),                          // rayon
    Rect(f64, f64),                       // largeur, hauteur
    Triangle { base: f64, height: f64 },
}

impl Shape {
    pub fn area(&self) -> f64
    pub fn name(&self) -> &'static str    // "circle", "rect", "triangle"
}
```
Utilise `match`. Pour π : `std::f64::consts::PI`.
