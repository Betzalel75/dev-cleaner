# Graph Report - dev-cleaner  (2026-12-19)

## Corpus Check
- 24 files · ~25,830 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 8 file(s) not represented in the graph (top: .slint 3, (none) 2, .desktop 1)

## Summary
- 348 nodes · 638 edges · 26 communities (13 shown, 13 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 15 edges (avg confidence: 0.64)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `0b7acdf9`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- app.rs
- clean.rs
- scan.rs
- with
- screenshot.rs
- rules.rs
- tools.rs
- package.json
- io.github.betzalel75.DevCleaner.yml
- Vue Analyse
- Vue Confirmation
- Vue Rapport
- Vue Rapport Simulation
- Vue Outils
- Vue Paramètres
- dev-cleaner
- release.yml
- build.sh
- update-version.mjs
- [2.0.1](https://github.com/Betzalel75/dev-cleaner/compare/v2.0.0...v2.0.1) (2026-12-19)

## God Nodes (most connected - your core abstractions)
1. `run()` - 21 edges
2. `Models` - 20 edges
3. `with` - 18 edges
4. `UiState` - 18 edges
5. `Msg` - 17 edges
6. `scan_roots()` - 13 edges
7. `handle_msg()` - 12 edges
8. `Config` - 11 edges
9. `refresh_selection()` - 10 edges
10. `set_model_rows()` - 10 edges

## Surprising Connections (you probably didn't know these)
- `by_project()` --references--> `Artifact`  [INFERRED]
  tests/safety.rs → src/scan.rs
- `Msg` --references--> `CleanResult`  [INFERRED]
  src/app.rs → src/clean.rs
- `Msg` --references--> `Artifact`  [INFERRED]
  src/app.rs → src/scan.rs
- `Msg` --references--> `ToolResult`  [INFERRED]
  src/app.rs → src/tools.rs
- `UiState` --references--> `Artifact`  [INFERRED]
  src/app.rs → src/scan.rs

## Import Cycles
- None detected.

## Communities (26 total, 13 thin omitted)

### Community 0 - "app.rs"
Cohesion: 0.11
Nodes (37): add_exclusion(), add_root(), artifact_item(), confirm_clean(), confirm_item(), enter_tools_view(), handle_msg(), invert_selection() (+29 more)

### Community 1 - "clean.rs"
Cohesion: 0.15
Nodes (22): artifact(), clean_items(), CleanResult, dry_run_ne_touche_rien(), echec_sur_chemin_manquant(), Outcome, Deleted, Failed (+14 more)

### Community 2 - "scan.rs"
Cohesion: 0.09
Nodes (30): ajout_et_doublons(), aller_retour_complet(), compatibilite_paths_conf_python(), Config, config_dir(), developpement_du_tilde(), Exclusions, expand_tilde() (+22 more)

### Community 4 - "with"
Cohesion: 0.05
Nodes (59): env, needs, runs-on, steps, if, needs, runs-on, steps (+51 more)

### Community 5 - "screenshot.rs"
Cohesion: 0.15
Nodes (6): artifact(), color(), HeadlessPlatform, main(), settle(), snapshot()

### Community 6 - "rules.rs"
Cohesion: 0.14
Nodes (6): badge_associe_au_type(), badge_for(), MAX_DEPTH, Rule, RULES, SKIP_DIRS

### Community 7 - "tools.rs"
Cohesion: 0.28
Nodes (10): commande_introuvable_erreur_propre(), docker_df(), docker_prune(), go_cache_dir(), go_cache_size(), go_clean_cache(), have_command(), is_executable() (+2 more)

### Community 11 - "package.json"
Cohesion: 0.11
Nodes (24): description, devDependencies, conventional-changelog-conventionalcommits@^9.3.1, semantic-release@^24.2.3, @semantic-release/changelog@^6.0.3, @semantic-release/commit-analyzer@^13.0.1, @semantic-release/exec@^7.0.3, @semantic-release/git@^10.0.1 (+16 more)

### Community 12 - "io.github.betzalel75.DevCleaner.yml"
Cohesion: 0.10
Nodes (19): app-id, append-path, env, command, CARGO_HOME, CARGO_NET_OFFLINE, finish-args, modules (+11 more)

### Community 22 - "release.yml"
Cohesion: 0.15
Nodes (12): concurrency, cancel-in-progress, group, name, on, push, workflow_dispatch, permissions (+4 more)

### Community 23 - "build.sh"
Cohesion: 0.62
Nodes (6): build_appimage(), build_deb(), build_flatpak(), build_rpm(), require_binary(), build.sh script

### Community 24 - "update-version.mjs"
Cohesion: 0.33
Nodes (4): cargoLock, cargoToml, packageJson, packageLock

### Community 25 - "[2.0.1](https://github.com/Betzalel75/dev-cleaner/compare/v2.0.0...v2.0.1) (2026-12-19)"
Cohesion: 0.40
Nodes (4): [2.0.1](https://github.com/Betzalel75/dev-cleaner/compare/v2.0.0...v2.0.1) (2026-12-19), [2.1.0](https://github.com/Betzalel75/dev-cleaner/compare/v2.0.1...v2.1.0) (2026-12-19), Bug Fixes, Features

## Knowledge Gaps
- **13 isolated node(s):** `dev-cleaner`, `ScanProgress`, `ScanDone`, `CleanProgress`, `CleanDone` (+8 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 127 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Config` connect `scan.rs` to `app.rs`?**
  _High betweenness centrality (0.033) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `Msg` (e.g. with `CleanResult` and `Artifact`) actually correct?**
  _`Msg` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `dev-cleaner`, `ScanProgress`, `ScanDone` to the rest of the system?**
  _13 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `app.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11250873515024458 - nodes in this community are weakly interconnected._
- **Why does `Msg` connect `app.rs` to `clean.rs`, `tools.rs`?**
  _High betweenness centrality (0.025) - this node is a cross-community bridge._
- **Should `scan.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08599033816425121 - nodes in this community are weakly interconnected._
- **Why does `jobs` connect `with` to `release.yml`?**
  _High betweenness centrality (0.020) - this node is a cross-community bridge._