# dev-cleaner v2.0 : nettoyage des artefacts de développement

Application **Rust + Slint** qui détecte et supprime les artefacts de build
(caches, `node_modules`, `target/`…) dans vos répertoires de développement,
avec interface graphique moderne, légère et 100 % locale.

![Vue Analyse](docs/screenshots/01-analyse.png)

C'est la réécriture complète en Rust de l'outil CLI Python d'origine, avec
les six évolutions recommandées dans son cahier des charges ; voir
[Couverture du cahier des charges](#couverture-du-cahier-des-charges).

## Caractéristiques

- **Léger et sobre** : ~19 Mo de binaire, ~20 Mo de RAM au repos, rendu
  100 % logiciel (aucun GPU requis), aucune donnée envoyée sur le réseau.
- **Interface moderne** : barre latérale, cartes de synthèse, listes
  sélectionnables, boîte de confirmation bloquante, le tout en français.
- **Sûr par conception** : seuls des répertoires d'artefact reconnus peuvent
  être supprimés, après sélection explicite et confirmation ; les sources,
  configurations et fichiers importants ne sont jamais touchés (garanti par
  des tests automatisés).

## Installation

### Prérequis

- Rust ≥ 1.95 (https://rustup.rs) pour compiler.
- Linux : bibliothèques usuelles X11/Wayland (`libxkbcommon`,
  `libxkbcommon-x11`, `libxcb`, `fontconfig`). Sur une distribution desktop
  classique, tout est déjà présent.
- Windows et macOS : rien à ajouter.

### Compilation

```sh
cargo build --release
# → target/release/dev-cleaner
```

### Paquets Linux

Les releases GitHub fournissent les paquets suivants :

- **DEB** : `sudo apt install ./dev-cleaner_<version>_amd64.deb`
- **RPM** : `sudo dnf install ./dev-cleaner-<version>-1.x86_64.rpm`
- **Flatpak** : `flatpak install --user ./dev-cleaner-<version>-x86_64.flatpak`
- **AppImage** : `chmod +x dev-cleaner-<version>-x86_64.AppImage` puis exécution directe.

### Lancement

```sh
./target/release/dev-cleaner
```

Au premier lancement, allez dans **Paramètres** pour indiquer les
répertoires racines à analyser (ex. `~/Projects`), puis **Analyse**.

## Utilisation

### Vue Analyse

Lancez l'analyse : chaque artefact reconnu apparaît avec son écosystème,
son **gestionnaire de paquets** (cargo, pnpm, npm, yarn, bun, maven,
gradle, cmake, pip, poetry, uv, go…), sa taille et son projet de rattachement.
Cochez ce que vous voulez nettoyer (case, ligne entière, ou boutons
*Tout sélectionner / Inverser*), puis validez.

L'interrupteur **Simulation** (dry-run) est disponible en un clic : rien
n'est supprimé, le rapport indique ce qui *serait* récupéré.

### Vue Rapport

Après chaque nettoyage : espace **avant / récupéré / après**, nombre de
suppressions, simulations et échecs, et le détail par artefact. En cas
d'échec partiel, la taille restante est re-mesurée sur le disque pour un
bilan honnête.

### Vue Outils

- **Docker** : `docker system df` (mesure) et `docker system prune -f` —
  les **volumes sont conservés** (pas de `--volumes`), comme dans la
  version Python.
- **Go** : taille du cache de compilation (`go env GOCACHE`) et
  `go clean -cache -testcache`, sans toucher aux sources ni aux modules.

### Vue Paramètres

- **Répertoires racines** analysés (le `~` est accepté).
- **Exclusions** : chemin de projet absolu (ex. `~/Work/client-a`, protège
  le projet et tout ce qu'il contient) ou motif de nom (ex. `*-prod`,
  `node_modules`).
- **Simulation par défaut** au démarrage.
- **Thème** clair ou sombre, mémorisé entre les sessions.
- Bouton **Protéger / Déprotéger** directement sur chaque ligne d'artefact.

## Fichiers de configuration

Tout vit dans `~/.config/dev-cleaner/` (Linux). Le format de
`paths.conf` est **identique à la version Python** : une racine par ligne,
`#` pour un commentaire, `~` accepté. Une installation existante est reprise
telle quelle.

| Fichier | Rôle |
| --- | --- |
| `paths.conf` | répertoires racines analysés |
| `exclusions.conf` | motifs de projets protégés |
| `settings.conf` | préférences (`dry-run = true`, `theme = light`) |

## Couverture du cahier des charges

Les six évolutions recommandées dans le README d'origine :

1. **Mode dry-run** : interrupteur Simulation dans la barre d'outils
   (+ option « simulation par défaut ») ; aucun fichier n'est touché.
2. **Sélection interactive** : cases à cocher individuelles, clic sur la
   ligne, tout sélectionner / décocher / inverser, puis **validation
   obligatoire** avec récapitulatif avant suppression.
3. **Détection intelligente** : écosystème + gestionnaire de paquets
   identifiés par les fichiers de verrouillage (`pnpm-lock.yaml`,
   `yarn.lock`, `bun.lock`, `package-lock.json`, `poetry.lock`, `uv.lock`…),
   et rattachement de chaque artefact à la racine de son projet.
4. **Rapport de nettoyage** : espace avant/après, espace réellement
   récupéré (re-mesuré sur disque en cas d'échec partiel), détail par item.
5. **Exclusions personnalisées** : motifs de nom ou chemins absolus, en
   un clic depuis la liste ; les artefacts protégés ne peuvent pas être
   sélectionnés.
6. **Tests automatisés** : `tests/safety.rs` et les tests unitaires
   vérifient que sources, configurations et fichiers importants ne sont
   **jamais** supprimés, que le dry-run ne touche rien, et que seules les
   cibles sélectionnées disparaissent.

```sh
cargo test          # 29 tests : détection, exclusions, dry-run, sécurité…
```

## Architecture

```
dev-cleaner/
├── Cargo.toml           # slint : backend winit + rendu logiciel, 0 autre dépendance
├── build.rs             # compilation de l'interface (style Fluent)
├── ui/                  # interface Slint (.slint)
│   ├── common.slint     # palette + types partagés
│   ├── widgets.slint    # boutons, interrupteurs, badges, lignes… dessinés à la main
│   └── app.slint        # fenêtre : 4 vues + boîte de confirmation + barre d'état
├── src/
│   ├── lib.rs           # crate dev_cleaner : logique métier SANS interface
│   ├── rules.rs         # règles d'artefacts, marqueurs, gestionnaires de paquets
│   ├── scan.rs          # parcours (profondeur 12, liens ignorés), tailles
│   ├── clean.rs         # suppression réelle ou simulée (dry-run)
│   ├── report.rs        # bilan avant/après/récupéré
│   ├── config.rs        # paths.conf (compat Python), exclusions, préférences
│   ├── tools.rs         # docker / go
│   ├── main.rs          # point d'entrée
│   └── app.rs           # colle UI ↔ métier (threads + canal, jamais de blocage)
├── tests/safety.rs      # scénarios de sécurité de bout en bout
├── examples/screenshot.rs  # rendu headless des vues (PNG)
└── docs/screenshots/    # captures de l'interface
```

La logique métier (crate `dev_cleaner`) ne dépend d'**aucune bibliothèque
externe** : elle est testable sans afficher de fenêtre. L'interface ne gèle
jamais : analyse, nettoyage et commandes externes tournent dans des threads
dédiés qui communiquent avec le fil d'événements via un canal dépouillé
toutes les 80 ms.

### Artefacts reconnus

| Répertoire | Écosystème | Marqueur requis dans le projet |
| --- | --- | --- |
| `target` | Rust / Maven | `Cargo.toml` ou `pom.xml` |
| `node_modules` | Node.js | `package.json` |
| `.next` / `.nuxt` / `.svelte-kit` | Next.js / Nuxt / SvelteKit | `package.json` |
| `.angular/cache` | Angular | `angular.json` |
| `__pycache__`, `.pytest_cache`, `.mypy_cache`, `.ruff_cache` | Python | aucun |
| `.gradle` | Gradle (cache projet) | `settings.gradle*` / `build.gradle*` |
| `build` | Build (Gradle/CMake) | `build.gradle*` ou `CMakeLists.txt` |
| `cmake-build-debug` / `cmake-build-release` | CMake | `CMakeLists.txt` |

Règles de sécurité du parcours : profondeur maximale 12, liens symboliques
ignorés, `.git`/`.venv`/`.idea`/`.vscode` jamais explorés, et l'intérieur
des artefacts n'est jamais exploré (un projet dans un `node_modules` n'est
pas un projet).

## Release

Les releases sont créées par semantic-release à partir des commits
conventionnels sur `master`. Le workflow GitHub Actions publie ensuite les
paquets DEB, RPM, Flatpak et AppImage sur la release GitHub correspondante.

## Licences

![License: GPL v3](https://img.shields.io/badge/license-GPLv3-blue).

Slint est sous licence GPL-3.0 / Royalty-free /
Commercial au choix. L'utilisation de l'application compilée avec la
bibliothèque Slint est couverte par la licence Royalty-free de Slint pour
les applications libres ; voir [Slint](https://slint.dev/licensing).
