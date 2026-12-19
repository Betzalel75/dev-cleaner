# Graph Report - dev-cleaner  (2026-12-19)

## Corpus Check
- 19 files · ~11,820 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: .slint 3, (none) 1)

## Summary
- 214 nodes · 462 edges · 21 communities (6 shown, 15 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 15 edges (avg confidence: 0.64)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `fab239e4`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- app.rs
- clean.rs
- scan.rs
- dev-cleaner
- screenshot.rs
- rules.rs
- tools.rs
- Vue Analyse
- Vue Confirmation
- Vue Rapport
- Vue Rapport Simulation
- Vue Outils
- Vue Paramètres
- dev-cleaner

## God Nodes (most connected - your core abstractions)
1. `run()` - 21 edges
2. `Models` - 20 edges
3. `UiState` - 18 edges
4. `Msg` - 17 edges
5. `scan_roots()` - 13 edges
6. `handle_msg()` - 12 edges
7. `Config` - 11 edges
8. `refresh_selection()` - 10 edges
9. `start_scan()` - 9 edges
10. `set_model_rows()` - 9 edges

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

## Communities (21 total, 15 thin omitted)

### Community 0 - "app.rs"
Cohesion: 0.12
Nodes (34): add_exclusion(), add_root(), artifact_item(), confirm_clean(), enter_tools_view(), handle_msg(), invert_selection(), Models (+26 more)

### Community 1 - "clean.rs"
Cohesion: 0.15
Nodes (22): artifact(), clean_items(), CleanResult, dry_run_ne_touche_rien(), echec_sur_chemin_manquant(), Outcome, Deleted, Failed (+14 more)

### Community 2 - "scan.rs"
Cohesion: 0.08
Nodes (30): ajout_et_doublons(), aller_retour_complet(), compatibilite_paths_conf_python(), Config, config_dir(), developpement_du_tilde(), Exclusions, expand_tilde() (+22 more)

### Community 5 - "screenshot.rs"
Cohesion: 0.15
Nodes (6): artifact(), color(), HeadlessPlatform, main(), settle(), snapshot()

### Community 6 - "rules.rs"
Cohesion: 0.15
Nodes (6): badge_associe_au_type(), badge_for(), MAX_DEPTH, Rule, RULES, SKIP_DIRS

### Community 7 - "tools.rs"
Cohesion: 0.28
Nodes (10): commande_introuvable_erreur_propre(), docker_df(), docker_prune(), go_cache_dir(), go_cache_size(), go_clean_cache(), have_command(), is_executable() (+2 more)

## Knowledge Gaps
- **13 isolated node(s):** `dev-cleaner`, `ScanProgress`, `ScanDone`, `CleanProgress`, `CleanDone` (+8 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 61 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Config` connect `scan.rs` to `app.rs`?**
  _High betweenness centrality (0.095) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `Msg` (e.g. with `CleanResult` and `Artifact`) actually correct?**
  _`Msg` has 3 INFERRED edges - model-reasoned connections that need verification._
- **What connects `dev-cleaner`, `ScanProgress`, `ScanDone` to the rest of the system?**
  _13 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `app.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12408163265306123 - nodes in this community are weakly interconnected._
- **Why does `Msg` connect `app.rs` to `clean.rs`, `tools.rs`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **Should `scan.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.0841813135985199 - nodes in this community are weakly interconnected._
- **Why does `handle_msg()` connect `app.rs` to `dev-cleaner`?**
  _High betweenness centrality (0.031) - this node is a cross-community bridge._