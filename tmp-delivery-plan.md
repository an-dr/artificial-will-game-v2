# Delivery plan: feature/game-engine-extensibility

This branch is delivered to `main` one isolated feature at a time instead of as one merge.

## Loop

1. Split the next feature from this branch onto its own branch made from `main` (cherry-picked commits only).
2. Push it; the user reviews it.
3. Deliver it to `main` (`an-dr-dev-integrate`, on the user's request).
4. Rebase this branch onto the new `main`; the delivered commits drop out.
5. Mark the feature delivered below and repeat until this branch is empty.

## Prerequisite: bones

Every feature pins a `vendor/bones` commit that is not on bones `main` yet (bones branch `feature/game-engine-extensibility`). Before a feature lands, the bones commits it pins must be delivered to bones `main`, and the feature's submodule pointer must point at the delivered bones commit.

## Features

| # | Feature | Commits | Bones pin | Depends on | Status |
| -: | --- | --- | --- | --- | --- |
| 1 | Dash, run, jump, and flash as game-defined extensions | `04d4393` build(bones): extension contracts, `149c469` feat | `38ea074` (4 commits past bones main) | — | in review on `feature/dash-run-jump-flash` |
| 2 | Menus on the engine state stack | `2e5d5e9` build(bones): characters, saves, screens, inspection, `ff4f4cf` feat | `a9c2436` | 1 | pending |
| 3 | Inspect entities in debug builds (F4) | `5dbb820` feat | `a9c2436` | 2 (bones bump) | pending |

Bones history was rewritten on 2026-12-07: `b6f04a1` (open the game engine to registered extensions) did not compile without `mut` in `bones-module-game-engine/src/lib.rs`; the fix was folded into it and every pin above moved to the rewritten commits.
