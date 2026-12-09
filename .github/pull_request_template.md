## Ticket

KAN-XXX

## Ce qui change

<!-- Décris en quelques lignes ce que fait cette PR et pourquoi. -->

## Comment tester

<!-- Les commandes ou les pages à ouvrir pour vérifier. -->

## Vérifications

- [ ] `cargo fmt --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test`
- [ ] `npm run types:check` et `npm run check`
- [ ] La CI GitHub Actions est verte
- [ ] Aucun secret versionné (`.env` ignoré, `.env.example` à jour si une variable a changé)
- [ ] README mis à jour si le lancement ou la configuration change