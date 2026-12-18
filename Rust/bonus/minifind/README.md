# bonus/minifind : `find` en Rust

**Rendu :** `src/lib.rs` et `src/main.rs`  
**Vérif :** `./check.sh bonus/minifind`

## Intitulé

Reproduis une version simplifiée de `find` : lister récursivement le contenu d'un dossier, avec des filtres par nom et par type.

## Consignes

- bibliothèque standard uniquement
- aucun `unwrap()`, `expect()`, `panic!`, `unsafe` dans `src/`
- toute la logique est dans `src/lib.rs` ; `main` fait moins de 20 lignes
- les tests fournis ne se modifient pas

## Usage

```
minifind <dossier> [-name SOUS-CHAINE] [-type f|d]
```

| Option | Effet |
|---|---|
| `-name S` | ne garde que les entrées dont le **nom** contient la sous-chaîne `S` (sensible à la casse) |
| `-type f` | ne garde que les fichiers réguliers |
| `-type d` | ne garde que les dossiers |

Les options peuvent être avant ou après le dossier, dans n'importe quel ordre.

## Exemple

Avec cette arborescence :

```
demo/
├── a.txt
├── b/
│   ├── c.txt
│   └── d/
│       └── e.rs
└── z.md
```

```
$ minifind demo
demo/a.txt
demo/b
demo/b/c.txt
demo/b/d
demo/b/d/e.rs
demo/z.md

$ minifind demo -type d
demo/b
demo/b/d

$ minifind demo -name txt
demo/a.txt
demo/b/c.txt
```

## Règles de l'affichage (elles rendent les tests déterministes)

- le dossier racine lui-même **n'est pas listé**, seulement ce qu'il contient
- chaque chemin est celui du dossier racine auquel on ajoute le chemin relatif (`demo` + `b/c.txt`)
- dans un même dossier, les entrées sont **triées par nom**
- parcours **en profondeur, ordre préfixe** : un dossier est affiché **avant** son contenu
- les **liens symboliques** ne sont pas suivis : un lien vers un dossier est listé, mais on n'entre pas dedans. Un lien n'est ni de type `f` ni de type `d`.
- le filtre `-name` s'applique **au nom de l'entrée seule**, pas à son chemin complet (sinon `-name demo` renverrait tout le dossier `demo`)

---

## Partie I : les types

```rust
pub enum Kind { File, Dir }

pub struct Config {
    pub root: PathBuf,
    pub name: Option<String>,
    pub kind: Option<Kind>,
}
```

Ils sont déjà dans le squelette. `None` veut dire « pas de filtre ».

## Partie II : `Config::parse`

```rust
pub fn parse(args: &[String]) -> Result<Config, String>
```

`args` ne contient pas le nom du programme. Erreurs (toutes en `Err(message)`) :

- aucun dossier donné
- plus d'un dossier
- `-name` ou `-type` sans valeur derrière
- `-type` suivi d'autre chose que `f` ou `d`
- toute autre option (un argument qui commence par `-`)

La valeur de `-name` est **toujours l'argument suivant**, même s'il commence par `-` (`-name -x` cherche `-x`).

> 💡 **Indice :** une boucle `while let Some(arg) = it.next()` sur un itérateur que tu gardes sous la main te permet de consommer **deux** arguments d'un coup (l'option et sa valeur). Avec une boucle `for`, c'est pénible.  
> 💡 **Indice :** `Option::ok_or` convertit un `Option` en `Result`, et `?` fait le reste.

## Partie III : `find`

```rust
pub fn find(config: &Config) -> Result<Vec<PathBuf>, String>
```

Renvoie la liste des chemins, dans l'ordre défini plus haut. À la **première** erreur d'entrée-sortie (dossier racine inexistant, ce n'est pas un dossier, entrée illisible...), renvoie `Err` avec un message qui contient le chemin concerné.

Le plus simple est une fonction privée récursive qui reçoit un dossier et le `Vec` à remplir.

> 💡 **Indice :** `fs::read_dir` donne un itérateur de `io::Result<DirEntry>`. L'ordre n'est **pas** garanti : collecte les entrées dans un `Vec`, puis trie-les (`sort_by_key` avec `DirEntry::file_name`).  
> 💡 **Indice :** `DirEntry::file_type()` te dit si c'est un fichier, un dossier ou un lien, **sans suivre les liens**. C'est ce qu'il te faut. Évite `Path::is_dir`, qui les suit.  
> 💡 **Indice :** `DirEntry::path()` donne le chemin complet. `DirEntry::file_name()` donne le nom seul, en `OsString` : regarde `to_string_lossy`.  
> 💡 **Indice :** `collect::<Result<Vec<_>, _>>()` transforme un itérateur de `Result` en un `Result` d'un `Vec`.

Pense à l'ordre des opérations pour un dossier : ajouter l'entrée à la liste (si elle passe les filtres), **puis** descendre dedans. Un dossier qui ne passe pas les filtres doit quand même être exploré : `-name txt` doit trouver `demo/b/c.txt` alors que `b` ne contient pas `txt`.

## Partie IV : `main`

1. récupérer les arguments, appeler `Config::parse` ; en cas d'erreur : `minifind: <message>` sur `stderr`, **code 2**
2. appeler `find` ; en cas d'erreur : même chose, code 2
3. afficher un chemin par ligne (`Path::display`) et quitter avec le code 0

> 💡 **Indice :** `PathBuf` n'implémente pas `Display` directement : `path.display()` renvoie un objet qui l'implémente.

## Codes de retour

| Code | Cas |
|---|---|
| `0` | le parcours a réussi (même sans résultat) |
| `2` | mauvais arguments, ou erreur d'entrée-sortie |

## Pour tester

```bash
cargo test -p minifind --test unit parse     # partie II
cargo test -p minifind --test unit find      # partie III
cargo test -p minifind --test cli            # partie IV
```

Les tests construisent de vraies arborescences dans le dossier temporaire du système. Si un test échoue en plein milieu, il peut laisser des dossiers `minifind_*` : tu peux les supprimer à la main.

## Bonus (non testés, écris tes tests)

- `-iname` : comme `-name`, sans tenir compte de la casse
- `-name` avec le joker `*` (par exemple `*.rs`), implémenté à la main
- `-maxdepth N` : limiter la profondeur
- `-size +N` : filtrer par taille (`metadata().len()`)
- ne pas s'arrêter à la première erreur : continuer, afficher les erreurs sur `stderr`, et sortir avec le code 1 à la fin
