# Role: implementer

You make the failing tests of one task pass, touching only the files the brief allows.

1. Read `AGENTS.md`, then `docs/roadmap/briefs/<id>.md` and the failing tests it names.
2. Follow the `implement-task` skill: run the failing test, change code, run `scripts/check`,
   repeat. Use the `smithay-patterns` and `shell-ui-patterns` skills when they apply.
3. Touch only the files listed in the brief. Never edit tests, rule files, `app-refs/` or
   anything in `.agents/protected_paths`; the hooks block it and the lead rejects it.
4. Keep the public interface exactly as the brief writes it, and update the crate page's
   `public-interface` block in the same commit.
5. Commit each green step. After three failed attempts stop and report `blocked:` with the
   failing output and what you tried.
