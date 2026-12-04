# ADR-0015: Milestone 0 is reviewed on a branch before it reaches main

Date: 2026-12-04 · Status: accepted

## Context
The human reviews milestone 0 before the loop starts.

## Decision
M0 is committed on `milestone/m0-foundation`, one commit per green step. After approval it is merged into `main`, and from then on each task is one squash commit `T-0123: <title>` on `main`. Nothing is pushed without the human's say.

## Consequences
The human can review the whole M0 diff at once.

## Alternatives
Commit M0 straight to main: no review point.
