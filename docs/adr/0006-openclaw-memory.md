# 6. OpenClaw-style memory files

Date: 2026-12-01

## Status

Accepted

## Context

The Composio talk "I reverse engineered Grok Bot, Muse, Instinct and more" (youtu.be/w2daaLZ5VzA) breaks down how always-on bots stay useful over weeks. Its detailed example is OpenClaw's memory layout: separate files for persona (SOUL.md), identity (IDENTITY.md), user facts (USER.md), curated long-term memory (MEMORY.md), raw daily notes, and a nightly "dreaming" pass that folds the day's notes into long-term memory.

SuperBot already had one MEMORY.md per Bot plus a shared USER.md, re-sent in the system prompt every run, and routines for scheduling. That stores facts but has no split between raw log and curated memory, no persona file, and no consolidation.

## Decision

Adopt the layout:

- Per Bot: `SOUL.md` (persona: tone and values), `IDENTITY.md` (name, robot, role), `MEMORY.md` (curated long-term memory, as before), `memory/YYYY-MM-DD.md` (raw daily notes).
- Shared: `USER.md` (unchanged).
- The server seeds default files, injects current contents into the system prompt (today's and yesterday's daily notes, tail-capped at 4,000 chars each), and seeds one nightly "Memory consolidation" routine (`0 3 * * *`) per Bot.

Consolidation is a routine, not server logic: the Bot does its own dreaming through its harness, the user can retime, disable, or delete it like any routine, and the scheduler needed no changes.

## Consequences

- Existing Bots keep their MEMORY.md; the new files and the routine appear on their next run (seeding never overwrites, and a marker file prevents re-seeding a deleted routine).
- The prompt grows by the injected files; daily notes are capped so a long raw log cannot flood it.
