# cli-rust-foundation

Base Rust partagee pour les CLI perso sous `~/Projets`.

Objectifs:
- fournir des primitives Rust minimales pour remplacer `gum spin`;
- servir de bootstrap public pour des repos autonomes;
- garder `src/` et `target/` comme conventions Cargo normales;
- eviter toute dependance implicite vers `~/.dotfiles`.

Positionnement:
- ce repo est une base canonique publiable;
- chaque outil public peut copier ou adapter ces primitives dans son propre repo;
- l'autonomie du repo cible reste prioritaire sur une dependance locale inter-repos.

Contenu v1:
- `src/lib.rs`: detection TTY, theme clair/sombre, nettoyage terminal et spinner Rust;
- `examples/spinner-runner.rs`: exemple minimal pour executer une commande sous spinner.

Usage de l'exemple:

```bash
cargo run --example spinner-runner -- --title "Operation en cours..." -- /usr/bin/true
```

