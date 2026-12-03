# onelauncher pr test

A small repo that copies the pull request rules from Polyfrost/OneLauncher so the queue can be tested end to end without touching their repo.

The rules copied here:

- `.github/workflows/changeset_check.yml` is the same gate OneLauncher runs. A pull request has to add a file under `.changeset/` or carry the `no changeset` label.
- `.github/PULL_REQUEST_TEMPLATE.md` is their template verbatim.
- `.changeset/*.md` files use the same front matter, a release type and a one line description.

Accepted by the gate, rejected without it, exactly like the real repo.
