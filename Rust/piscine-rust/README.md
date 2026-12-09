# 🦀 La Piscine Rust

Apprendre Rust en le pratiquant : pas de roman, des tests qui échouent, et c'est à toi de les faire passer.
Ce repo ne contient **aucune solution**, seulement des sujets, des squelettes et des tests.

## Démarrage

```bash
# 1. installer Rust : https://rustup.rs  (puis : rustup component add rustfmt clippy)
# 2. aller dans le premier exercice
cd r00/ex00
cat README.md          # le sujet
$EDITOR src/lib.rs     # ton code (remplace les todo!())
cargo test             # itère jusqu'au vert
# 3. vérification "à la 42" (depuis la racine du repo)
cd ../.. && ./check.sh r00/ex00
```

## Les règles

- Tu ne modifies **que** `src/` (jamais `tests/`, jamais `Cargo.toml`)
- Un exercice n'est validé que si `./check.sh` donne **OK** : `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`
- Interdits dans `src/` : `unsafe`, `unwrap()`, `expect()`, `todo!()`, `#[allow(...)]` (la première ligne `#![allow(...)]` des squelettes est là pour que ça compile : **supprime-la**)
- Pas de crate externe
- Pas de solution copiée d'un LLM. Tu peux demander "explique-moi cette erreur", pas "fais l'exo".
- Bloqué 45 min : relis l'erreur du compilateur mot par mot (`rustc --explain EXXXX`), puis cherche **le** type ou **la** méthode concerné dans la doc, pas tout le chapitre.
- Rythme conseillé : 1 module par jour.

## Les modules

| Module | Thème | Au programme |
|---|---|---|
| [`r00`](r00/README.md) | Bases | variables, mutabilité, types, `if` / `loop` / `while` / `for`, fonctions, tuples |
| [`r01`](r01/README.md) | Ownership | move, borrow `&` / `&mut`, slices, `String` vs `&str` |
| [`r02`](r02/README.md) | Structs & enums | `struct`, `impl`, `enum`, `match`, `if let` |
| [`r03`](r03/README.md) | Gestion d'erreurs | `Option`, `Result`, `?`, erreurs custom, `Display`, `From` |
| [`r04`](r04/README.md) | Collections & itérateurs | `Vec`, `HashMap`, `BTreeMap`, `HashSet`, `map` / `filter` / `fold` / `collect` |
| [`r05`](r05/README.md) | Traits & génériques | `trait`, méthodes par défaut, `dyn`, bounds, `Display`, `Add`, `From`, `Iterator`, closures |
| [`r06`](r06/README.md) | Lifetimes | annotations `'a`, structs avec références, plusieurs lifetimes |
| [`r07`](r07/README.md) | Pointeurs intelligents & modules | `Box`, `Rc`, `RefCell`, `mod`, `pub`, génériques |
| [`r08`](r08/README.md) | Concurrence | `thread::spawn`, `join`, `mpsc`, `Arc<Mutex<T>>`, `move` |
| [`r09`](r09/README.md) | Rush final | un mini `grep` complet en CLI |

À la fin de chaque module, fais l'**exam** (voir [`exam/README.md`](exam/README.md)).
