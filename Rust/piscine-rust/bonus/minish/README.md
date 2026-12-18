# bonus/minish : un mini shell en Rust

**Rendu :** `src/lib.rs` et `src/main.rs`  
**Vérif :** `./check.sh bonus/minish`

## Intitulé

Écris un petit shell interactif : il lit des lignes, les découpe en commandes, exécute des commandes internes (`cd`, `pwd`, `echo`, `exit`) ou des programmes externes, et gère la redirection de sortie.

C'est le plus gros projet des trois. Il est découpé en étapes qui se testent **séparément** : ne passe à la suivante que quand la précédente est verte.

## Consignes

- bibliothèque standard uniquement
- aucun `unwrap()`, `expect()`, `panic!`, `unsafe` dans `src/`
- **n'utilise pas `std::env::set_current_dir`** : le shell garde son dossier courant dans son propre état (`Shell::cwd`) et le transmet aux programmes qu'il lance. Un état global du processus rendrait les tests dépendants les uns des autres.
- les tests fournis ne se modifient pas
- les tests qui lancent de vrais programmes (`printf`, `touch`, `sh`...) ne tournent que sous Unix

## Ce que sait faire `minish`

```
$ minish
minish$ echo hello   world
hello world
minish$ echo "a   b" > out.txt
minish$ cd /tmp
minish$ pwd
/tmp
minish$ printf "hi\n" >> out.txt
minish$ nope
minish: nope: command not found
minish$ exit 3
```

- **commandes internes** : `cd [dossier]`, `pwd`, `echo [mots...]`, `exit [code]`
- **commandes externes** : tout le reste, cherché dans le `PATH`
- **guillemets** : `"..."` et `'...'` regroupent des mots
- **redirection** : `> fichier` (écrase) et `>> fichier` (ajoute) à la fin de la commande
- chaque commande laisse un **statut** (0 = succès), mémorisé par le shell
- le prompt `minish$ ` n'est affiché **que si l'entrée est un terminal**, pour pouvoir piloter le shell avec un tube sans polluer la sortie

---

## Étape 1 : découper une ligne (`tokenize`)

```rust
pub fn tokenize(line: &str) -> Result<Vec<String>, String>
```

Découpe la ligne en mots.

- les mots sont séparés par des espaces blancs (nombre quelconque)
- `"..."` et `'...'` regroupent des caractères (espaces compris) en **un seul** mot, et les guillemets disparaissent du résultat
- un guillemet qui n'est jamais refermé est une erreur
- les guillemets peuvent se coller au texte : `a"b c"d` donne un seul mot `ab cd`
- **cas piège** : `echo ""` donne **deux** mots, dont un mot vide. Un mot vide entre guillemets existe, un mot « absent » non.

```
tokenize("echo  hello   world")      == ["echo", "hello", "world"]
tokenize(r#"echo "a  b""#)            == ["echo", "a  b"]
tokenize("echo 'say \"hi\"'")        == ["echo", "say \"hi\""]
tokenize(r#"echo "abc"#)              == Err(...)
```

> 💡 **Indice :** parcours la ligne caractère par caractère avec **un petit automate** : un `Option<char>` qui retient « je suis dans des guillemets, et ce sont ceux-là », et un `bool` qui retient « je suis en train de construire un mot ». C'est ce `bool` qui distingue le mot vide `""` d'un simple espace.  
> 💡 **Indice :** `std::mem::take` vide une `String` en la renvoyant, pratique pour terminer un mot.

## Étape 2 : comprendre une commande (`parse`)

```rust
pub struct Command { pub program: String, pub args: Vec<String>, pub stdout: Option<Redirect> }
pub enum Redirect { Truncate(String), Append(String) }

pub fn parse(line: &str) -> Result<Option<Command>, String>
```

Transforme une ligne en `Command`.

- ligne vide ou blanche : `Ok(None)` (rien à faire, ce n'est pas une erreur)
- le premier mot est le programme, les suivants sont ses arguments
- `>` suivi d'un nom de fichier donne `Redirect::Truncate(fichier)`, `>>` donne `Redirect::Append(fichier)`
- erreurs (`Err(message)`) : erreur de `tokenize`, redirection sans nom de fichier, redirection sans commande (`> f`), plus d'une redirection, ou un mot après le nom du fichier (`echo a > f g`)

`>` et `>>` doivent être **entourés d'espaces** (`echo hi>f` n'est pas géré).

> **Limite connue :** comme `tokenize` ne conserve pas l'information « ce mot était entre guillemets », `echo ">"` est vu comme une redirection. C'est une limite assumée de ce sujet. La corriger est un bon bonus (voir à la fin).

> 💡 **Indice :** appelle `tokenize`, puis parcours les mots avec un itérateur que tu gardes sous la main : quand tu vois `>` ou `>>`, tu consommes le mot suivant avec `it.next()`.

## Étape 3 : l'état du shell (`Shell`)

```rust
pub struct Shell { pub cwd: PathBuf, pub last_status: i32 }

pub enum Outcome { Continue, Exit(i32) }

impl Shell {
    pub fn new(cwd: PathBuf) -> Shell
    pub fn run_line(&mut self, line: &str, out: &mut dyn Write, err: &mut dyn Write) -> Outcome
}
```

- `new` démarre avec le dossier donné et un statut à `0`
- `run_line` exécute **une** ligne. Les commandes internes écrivent dans `out`, les messages d'erreur du shell dans `err`. Elle met à jour `last_status` et renvoie `Outcome::Exit(code)` seulement pour `exit`.
- ligne vide : ne fait rien, **ne touche pas** à `last_status`
- erreur de syntaxe (`parse` échoue) : message `minish: <erreur>` dans `err`, statut `2`, le shell continue

C'est `run_line` qui est testée. Elle contient un gros `match` sur le nom du programme, que tu peux découper en méthodes privées (une par commande interne).

### Les commandes internes

| Commande | Comportement | Statut |
|---|---|---|
| `echo a b c` | écrit `a b c` suivi de `\n` (juste `\n` sans argument) | `0` |
| `pwd` | écrit le dossier courant suivi de `\n` | `0` |
| `cd D` | change `cwd`. `D` peut être relatif (à `cwd`) ou absolu, `..` marche | `0`, ou `1` si `D` n'existe pas ou n'est pas un dossier (message sur `err`, `cwd` inchangé) |
| `cd` (sans argument) | va dans `$HOME` ; si `HOME` n'est pas défini, message sur `err` | `0` ou `1` |
| `exit` | quitte avec le dernier statut (`last_status`) | |
| `exit N` | quitte avec le code `N` | |
| `exit abc` | message sur `err`, le shell **ne quitte pas** | `2` |

> 💡 **Indice :** pour `cd`, `fs::canonicalize` résout `..`, les liens et vérifie que le chemin existe, le tout en un appel. Joins d'abord l'argument à `self.cwd` avec `Path::join` : si l'argument est absolu, `join` le garde tel quel. Vérifie ensuite que le résultat est bien un dossier (`Path::is_dir`).  
> 💡 **Indice :** `std::env::var("HOME")` renvoie un `Result`.

### Les commandes externes

Tout programme qui n'est pas interne est lancé avec `std::process::Command` (que tu renommeras à l'import pour éviter la collision avec **ton** type `Command`) :

- le programme est cherché dans le `PATH` (c'est le comportement par défaut de `process::Command`)
- il est lancé **dans `self.cwd`** (`current_dir`)
- il hérite de l'entrée et de la sortie du shell
- son statut devient `last_status`
- programme introuvable : message `minish: <programme>: command not found` dans `err`, statut `127`
- programme trouvé mais impossible à lancer (droits...) : message dans `err`, statut `126`
- programme tué par un signal (pas de code de sortie) : statut quelconque non nul de ton choix

> 💡 **Indice :** `process::Command::status()` lance et attend. `ExitStatus::code()` renvoie un `Option<i32>`.  
> 💡 **Indice :** `io::Error::kind()` renvoie un `ErrorKind`, dont une variante est `NotFound`.

## Étape 4 : les redirections

Si la commande porte une redirection :

- le fichier est **relatif à `self.cwd`**
- `>` crée ou écrase le fichier, `>>` crée ou ajoute à la fin
- le fichier est ouvert **avant** d'exécuter la commande, même si la commande n'écrit rien
- s'il est impossible à ouvrir : message dans `err`, statut `1`, **la commande n'est pas exécutée**
- pour une commande interne : la sortie va dans le fichier au lieu de `out`
- pour une commande externe : le fichier devient la sortie standard du programme

> 💡 **Indice :** `OpenOptions` avec `.write(true)`, `.create(true)`, et selon le cas `.truncate(true)` **ou** `.append(true)`. Ne combine pas les deux.  
> 💡 **Indice :** les commandes internes peuvent écrire dans un `&mut dyn Write`. Choisis **une fois** la destination (`out` ou le fichier), puis écris dedans : une seule branche de code pour les deux cas.  
> 💡 **Indice :** `Stdio::from(file)` transforme un `File` en sortie d'un processus fils.

## Étape 5 : la boucle (`main`)

`main` est le **REPL** (read, eval, print, loop) :

1. dossier courant initial = `std::env::current_dir()`, créer le `Shell`
2. répéter : si l'entrée est un terminal, afficher `minish$ ` (et **vider** la sortie : le prompt n'a pas de `\n`) ; lire une ligne ; l'exécuter avec le vrai `stdout` / `stderr`
3. sur `Outcome::Exit(code)` : quitter immédiatement avec ce code, **sans lire la suite**
4. fin de l'entrée (EOF) : quitter avec `last_status`

> 💡 **Indice :** `std::io::IsTerminal` (méthode `is_terminal()`) est disponible sur `Stdin` depuis Rust 1.70.  
> 💡 **Indice :** `BufRead::read_line` renvoie `Ok(0)` à la fin de l'entrée. Elle **ajoute** à la chaîne : pense à la vider à chaque tour.  
> 💡 **Indice :** `io::stdout().flush()` demande `use std::io::Write`.

## Codes de retour du binaire

| Code | Cas |
|---|---|
| `N` | `exit N` |
| `last_status` | fin de l'entrée (EOF) sans `exit` |
| `1` | impossible de lire le dossier courant au démarrage |

## Pour tester

```bash
cargo test -p minish --test unit tokenize    # étape 1
cargo test -p minish --test unit parse       # étape 2
cargo test -p minish --test unit builtin     # étape 3, commandes internes
cargo test -p minish --test unit external    # étape 3, commandes externes (Unix)
cargo test -p minish --test unit redirect    # étape 4
cargo test -p minish --test cli              # étape 5
```

Pour essayer à la main :

```bash
cargo run -q -p minish
printf 'echo hi\npwd\nexit 3\n' | cargo run -q -p minish; echo "code: $?"
```

## Bonus (non testés, écris tes tests)

- **les variables** : `$VAR` remplacé par la valeur de l'environnement, `$?` par le dernier statut, rien dans les `'...'` (il faudra que `tokenize` te dise si un mot était entre guillemets : c'est aussi ce qui règle la limite connue de l'étape 2)
- **les tubes** : `ls | grep foo`, en enchaînant des `process::Command` avec `Stdio::piped()`
- **la redirection d'entrée** : `cmd < fichier`
- **`export VAR=val`** et un environnement propre au shell
- **les erreurs sur stderr** : `2>` et `2>&1`
- `echo -n`, et le caractère d'échappement `\`
- **Ctrl-C** qui interrompt le programme lancé sans tuer le shell (c'est difficile sans crate externe, mais regarde comment fonctionnent les signaux)
