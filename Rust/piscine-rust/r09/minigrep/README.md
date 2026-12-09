# r09 : minigrep (rush final)

**Rendu :** `src/lib.rs` et `src/main.rs`  
**Vérif :** `./check.sh r09/minigrep`

```
minigrep [-i] [-n] <pattern> <fichier>
```

- `-i` : ignore la casse
- `-n` : préfixe chaque ligne par son numéro (à partir de 1) : `3:Hello again`
- les options peuvent être dans n'importe quel ordre, mais **avant** les deux arguments positionnels
- recherche de sous-chaîne simple (pas de regex)

## API demandée (`src/lib.rs`)

```rust
pub struct Config { pub pattern: String, pub path: String, pub ignore_case: bool, pub line_numbers: bool }

impl Config {
    pub fn parse(args: &[String]) -> Result<Config, String>   // args SANS le nom du programme
}

pub fn search(content: &str, config: &Config) -> Vec<String>  // lignes déjà formatées (avec "N:" si -n)
pub fn run(config: &Config) -> Result<usize, String>          // lit le fichier, affiche les lignes, renvoie le nombre de matches
```

`Config::parse` renvoie `Err(message)` s'il manque un argument, s'il y en a trop, ou si une option est inconnue.

## Binaire (`src/main.rs`)

Codes de retour, façon `grep` :

| Code | Cas |
|---|---|
| `0` | au moins une ligne trouvée |
| `1` | aucune ligne trouvée |
| `2` | erreur (mauvais arguments, fichier illisible...) : message sur **stderr** |

## Contraintes

- aucun `unwrap()` / `expect()` / `panic!`
- `main` reste court : tout le travail est dans la lib
- tests unitaires et d'intégration fournis dans `tests/` : ils doivent passer, tu peux en ajouter
