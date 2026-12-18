# Bonus : trois outils shell en Rust

Trois rushs dans l'esprit de `r09/minigrep` : un sujet, un squelette, des tests. **Aucune solution.**

| Projet | Ce que tu reproduis | Difficulté | Ce que ça fait pratiquer |
|---|---|---|---|
| [`miniwc`](miniwc/README.md) | `wc` | ★☆☆ | `Read` / `Write`, traits (`Add`), options, stdin, multi-fichiers |
| [`minifind`](minifind/README.md) | `find` | ★★☆ | récursion, `fs::read_dir`, `Path` / `PathBuf`, tri, erreurs d'E/S |
| [`minish`](minish/README.md) | un mini shell | ★★★ | parsing, `process::Command`, état, redirections, REPL |

Ordre conseillé : `miniwc`, `minifind`, `minish`. Compte une demi-journée à une journée par projet.

## Installation dans ton repo

Copie le dossier `bonus/` à la racine de `piscine-rust/`, puis fais deux modifications à la main :

1. **`Cargo.toml`** (racine) : ajoute `"bonus/*"` à la liste `members` :
   ```toml
   members = ["r0[0-8]/ex*", "r09/minigrep", "bonus/*"]
   ```
2. **`check.sh`** : sur la ligne `targets=(r0[0-8]/ex* r09/minigrep)`, ajoute `bonus/*` :
   ```bash
   targets=(r0[0-8]/ex* r09/minigrep bonus/*)
   ```

Vérifie avec `./check.sh bonus/miniwc` (il doit afficher `KO`, tu n'as rien codé). Pour un projet précis, donne toujours son chemin complet : `./check.sh bonus/minifind`.

## Les règles (les mêmes que le reste de la piscine)

- tu ne modifies que `src/`, jamais `tests/` ni `Cargo.toml`
- interdits dans `src/` : `unsafe`, `unwrap()`, `expect()`, `todo!()`, `#[allow(...)]`
- pas de `panic!` non plus (`check.sh` ne le cherche pas, mais le sujet l'interdit)
- pas de crate externe
- `cargo fmt`, `cargo clippy -- -D warnings` et `cargo test` doivent passer
- pas de solution copiée d'un LLM : "explique-moi cette erreur", oui. "fais l'exo", non.

## Comment s'y prendre

Chaque sujet est découpé en parties, **dans l'ordre où il faut les coder**. Après chaque partie, lance seulement les tests de cette partie, par exemple :

```bash
cargo test -p miniwc --test unit counts
```

La fin de chaque sujet liste des bonus non testés : pour eux, tu écris tes propres tests, avant le code.
