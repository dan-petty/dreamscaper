# Design

## Decisions

- Copy the template text now. Copier then finds the same text on the next update, so no conflict arises.
- Keep the placeholder line `Product: <one line: ...>` of `openspec/config.yaml`. The file is template-owned, and the next Copier update would overwrite a fact written there.

## Rejected alternatives

- Wait for the Copier update: the next release of the template reaches the repository only after Renovate opens its pull request, so the old sentences stay in force until then.
- Edit the sentences in place with new wording: the next Copier update would conflict with the template text.
