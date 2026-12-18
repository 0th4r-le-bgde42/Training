# bonus/miniwc : `wc` en Rust

**Rendu :** `src/lib.rs` et `src/main.rs`  
**Vérif :** `./check.sh bonus/miniwc`

## Intitulé

Reproduis une version simplifiée de `wc` : compter les lignes, les mots et les octets de fichiers, ou de l'entrée standard.

## Consignes

- bibliothèque standard uniquement
- aucun `unwrap()`, `expect()`, `panic!`, `unsafe` dans `src/`
- toute la logique est dans `src/lib.rs` ; `main` fait **moins de 15 lignes**
- les tests fournis (`tests/unit.rs`, `tests/cli.rs`) ne se modifient pas, mais tu peux ajouter les tiens dans un autre fichier de `tests/`

## Usage

```
miniwc [-l] [-w] [-c] [FICHIER]...
```

| Option | Compte |
|---|---|
| `-l` | les lignes |
| `-w` | les mots |
| `-c` | les octets |

- sans aucune option : les trois, dans l'ordre **lignes, mots, octets**
- avec des options : seulement celles demandées, **toujours dans le même ordre** lignes, mots, octets (`-c -l` affiche d'abord les lignes)
- sans fichier : lit l'entrée standard
- avec plusieurs fichiers : une ligne par fichier, puis une ligne `total`

## Exemples

```
$ printf 'hello world\nfoo\n' | miniwc
2 3 16

$ miniwc a.txt
1 2 4 a.txt

$ miniwc -l a.txt b.txt
1 a.txt
1 b.txt
2 total
```

Format : les nombres sont séparés par **un seul espace**, suivis d'un espace et du nom, s'il y en a un. Pas d'alignement en colonnes.

---

## Partie I : compter

```rust
pub struct Counts { pub lines: usize, pub words: usize, pub bytes: usize }
impl Counts { pub fn of(text: &str) -> Counts }
```

- **lignes** : le nombre de caractères `\n` (comme le vrai `wc`). `"a\nb"` fait **1** ligne, pas 2.
- **mots** : suites de caractères non blancs séparées par des espaces blancs
- **octets** : la longueur en octets (`"é"` fait 2)

> 💡 **Indice :** `str::matches`, `str::split_whitespace`, `str::len`. N'utilise pas `str::lines`, il ne compte pas comme `wc`.

## Partie II : additionner

Pour calculer la ligne `total`, il faut additionner des `Counts`. Implémente le trait `std::ops::Add` pour `Counts`, pour pouvoir écrire `a + b`.

> 💡 **Indice :** tu as déjà fait ça avec `Point` (`r05/ex02`). `Counts` dérive `Default` : `Counts::default()` donne trois zéros, pratique pour démarrer une somme.

## Partie III : les options

```rust
pub struct Options { pub lines: bool, pub words: bool, pub bytes: bool }
impl Options {
    pub fn parse(args: &[String]) -> Result<(Options, Vec<String>), String>
}
```

`parse` reçoit les arguments **sans** le nom du programme, et renvoie les options et la liste des fichiers.

- `-l`, `-w`, `-c` activent chacune leur champ
- si **aucune** des trois n'est présente, les trois champs sont à `true`
- les options peuvent être placées n'importe où (avant, entre ou après les fichiers)
- tout autre argument qui commence par `-` et fait plus d'un caractère est une erreur (`Err(...)` avec un message lisible)
- tout le reste est un nom de fichier

> 💡 **Indice :** pense à un `bool` qui retient « l'utilisateur a donné au moins une option ». Une fois la boucle terminée, c'est lui qui décide s'il faut tout activer.

## Partie IV : l'affichage

```rust
pub fn format_counts(c: &Counts, opts: &Options, label: Option<&str>) -> String
```

Renvoie **une ligne sans `\n` final** : les nombres demandés par `opts` séparés par un espace, puis ` label` s'il y en a un.

```
format_counts(&Counts{lines:3, words:5, bytes:21}, tous, None)           == "3 5 21"
format_counts(&Counts{lines:3, words:5, bytes:21}, tous, Some("f.txt"))  == "3 5 21 f.txt"
format_counts(&Counts{lines:3, words:5, bytes:21}, seulement_lignes, None) == "3"
```

> 💡 **Indice :** construis un `Vec<String>` avec les nombres sélectionnés, puis cherche `slice::join`.

## Partie V : `run`

```rust
pub fn run<R: Read, W: Write, E: Write>(
    opts: &Options,
    files: &[String],
    stdin: &mut R,
    out: &mut W,
    err: &mut E,
) -> i32
```

C'est le cœur du programme. Il ne touche **ni** à `std::io::stdin()` **ni** à `println!` : il reçoit ses entrées et ses sorties en paramètres, ce qui permet de le tester avec des `Vec<u8>` au lieu d'un vrai terminal.

Comportement :

- **sans fichier** : lit tout `stdin`, affiche une ligne (sans label)
- **avec fichiers** : pour chacun, lit le fichier et affiche sa ligne (avec le chemin comme label)
- **si plusieurs fichiers** : ajoute à la fin une ligne avec le label `total`
- **fichier illisible** : écris un message dans `err` (de la forme `miniwc: <chemin>: <erreur>`), **continue** avec les fichiers suivants, et renvoie le code 1 à la fin. Le fichier en échec ne compte pas dans le total.
- renvoie `0` si tout s'est bien passé

> 💡 **Indice :** `Read::read_to_string` lit un lecteur en entier. `writeln!(out, ...)` écrit dans n'importe quel `Write`, et renvoie un `Result` (à ne pas ignorer silencieusement : que fais-tu si la sortie est un tube fermé ?).  
> 💡 **Indice :** `fs::read_to_string` pour les fichiers. Il échoue sur du contenu qui n'est pas de l'UTF-8 : considère-le comme une erreur de lecture normale.

## Partie VI : `main`

`main` ne fait que :

1. récupérer les arguments (`std::env::args().skip(1)`)
2. appeler `Options::parse` ; en cas d'erreur : message sur `stderr` (`miniwc: ...`) et **code 2**
3. appeler `run` avec le vrai `stdin`, `stdout` et `stderr`
4. quitter avec le code renvoyé par `run` (`std::process::exit`)

> 💡 **Indice :** `io::stdin().lock()`, `io::stdout().lock()`, `io::stderr().lock()` implémentent `Read` / `Write`.

## Codes de retour

| Code | Cas |
|---|---|
| `0` | tout s'est bien passé |
| `1` | au moins un fichier n'a pas pu être lu |
| `2` | mauvaise utilisation (option inconnue) |

## Pour tester

```bash
cargo test -p miniwc --test unit counts      # partie I
cargo test -p miniwc --test unit add         # partie II
cargo test -p miniwc --test unit parse       # partie III
cargo test -p miniwc --test unit format      # partie IV
cargo test -p miniwc --test unit run         # partie V
cargo test -p miniwc --test cli              # partie VI
```

Les tests de `unit.rs` ne compilent pas tant que `Add` n'est pas implémenté pour `Counts` : c'est normal, commence par là.

## Bonus (non testés, écris tes tests)

- options groupées : `-lw` équivaut à `-l -w`
- `--` : tout ce qui suit est un nom de fichier, même s'il commence par `-`
- le nom `-` désigne l'entrée standard
- alignement en colonnes comme le vrai `wc` (largeur de la plus grande valeur)
- compter les caractères avec `-m`, et gérer proprement les fichiers qui ne sont pas de l'UTF-8
