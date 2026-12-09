# Sillon

Plateforme de découverte et de partage de musique : découvre des hits et des artistes émergents.

Projet étudiant (ESIEE-IT), en cours de construction.

## Stack

- **Back** : Laravel for Rust (framework en bêta, Axum + Tokio)
- **Front** : Inertia + React + Tailwind CSS v4, avec rendu serveur (SSR) possible
- **Base de données** : PostgreSQL 17, lancée avec Docker
- **Intégration** : API Spotify (derniers titres écoutés d'un utilisateur)

## Prérequis

- [Rust](https://rustup.rs) via rustup, Node.js LTS (la CI utilise Node 24), Git et Docker
- La commande `laravel` : `curl -fsSL https://laravel.com/install.sh | sh` (puis ouvrir un nouveau terminal)

Détails : [guide d'installation du framework](https://laravel.com/rust/docs/installation).

## Installation

1. Démarrer la base de données :

   docker compose up -d

2. Créer le fichier de configuration :

   cp .env.example .env

   Dans `.env`, renseigner :
   - `APP_KEY` : clé de chiffrement du projet (voir la doc du framework, section chiffrement)
   - `SPOTIFY_CLIENT_ID` et `SPOTIFY_CLIENT_SECRET` : à créer sur https://developer.spotify.com/dashboard, avec `http://127.0.0.1:8000/auth/spotify/callback` comme Redirect URI

3. Installer les dépendances du front :

   npm install

4. Créer les tables et les données de démonstration (efface la base existante) :

   laravel migrate:fresh --seed

5. Lancer l'application (serveur, file d'attente et Vite) :

   laravel dev

   Puis ouvrir http://127.0.0.1:8000

## Vérifications

Ce sont les mêmes que la CI GitHub Actions :

    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test
    npm run types:check
    npm run check
    npm run build

## Rendu serveur (SSR)

Activer `INERTIA_SSR=true` dans `.env`. En développement, Vite s'en charge. En production :

    npm run build:ssr
    node bootstrap/ssr/app.js

Si le serveur de rendu est arrêté, les pages sont rendues côté navigateur.

## Production

    npm run build
    cargo run --release

## Secrets

Ne jamais versionner `.env`. Le modèle `.env.example` ne contient aucune valeur secrète.

## Licence et crédits

Basé sur [Laravel for Rust](https://laravel.com/rust/docs), logiciel libre sous licence MIT. Voir `LICENSE.md`.