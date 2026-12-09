# Exam

Format, à chaque fin de module :

1. 1 heure, chrono lancé
2. Sans aide : ni LLM, ni solutions, ni tes anciens exercices ; seulement `cargo`, `rustc --explain` et la doc de la std (`cargo doc --open`)
3. Un énoncé tiré au hasard parmi 3 (lance un dé, ou `shuf -i 1-3 -n 1`)
4. Validé seulement si `./check.sh` donne OK sur l'exo d'exam
5. Pas validé : tu refais le module avant de retenter

Tu peux fabriquer tes propres sujets d'exam : prends un exercice du module, change l'énoncé (autre type, autre cas limite), réécris les tests toi-même.
