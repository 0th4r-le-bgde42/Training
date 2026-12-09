# r02/ex03 : TrafficLight

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r02/ex03`

```rust
pub enum TrafficLight { Red, Green, Yellow }

impl TrafficLight {
    pub fn next(self) -> TrafficLight   // Red -> Green -> Yellow -> Red
    pub fn duration_secs(&self) -> u32  // Red 30, Green 25, Yellow 5
}
```
