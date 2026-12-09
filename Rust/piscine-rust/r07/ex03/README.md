# r07/ex03 : modules

**Rendu :** `src/lib.rs`  
**Vérif :** `./check.sh r07/ex03`

Crée l'arborescence de modules suivante dans `src/lib.rs` (en `mod` inline, ou en fichiers si tu veux t'entraîner) :

```
geometry
├── area
│   ├── square(side: f64) -> f64      // side * side
│   └── rect(w: f64, h: f64) -> f64
├── perimeter
│   └── square(side: f64) -> f64      // 4 * side
└── describe_square(side: f64) -> String
```
`describe_square(2.0)` renvoie `"side=2 area=4 perimeter=8"`.

Tout est `pub`, sauf ce que tu ajoutes comme helper interne (`pub(crate)` ou privé). Le test d'intégration ne voit que l'API publique.
