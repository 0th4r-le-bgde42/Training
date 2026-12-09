# r08/ex01 : channel_squares

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r08/ex01`

```rust
pub fn channel_squares(n: u32) -> Vec<u32>
```
Lance **un thread producteur** qui envoie `1*1, 2*2, ..., n*n` dans un canal `mpsc`. Le thread principal reçoit tout et renvoie le `Vec` dans l'ordre. `channel_squares(0)` renvoie `[]`.
