Task: resolve merge conflicts from origin/dev-001 in CHANGELOG.md, two ada .ali files, docs/pages/settings.md.
Plan: inspect markers, keep both sides' intent; .ali are generated, take base side or regenerate-like.
Resolved: CHANGELOG + settings.md keep both Fortran and R entries; .ali files set to base text (only timestamps differed). No markers left. Gate not run (needs R, fpm).
