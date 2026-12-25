## Changelog
- Open PR is a form inside Changes: a title, a text with the commits or the template of the repository, the branch it goes into and a draft switch. What you wrote stays when the form is closed or GitHub refuses.

## Progress
- `PrStage::Creating` is written to the store before `gh pr create`, so a PR made just before Usta fell is found and not made twice.
- `cockpit/forge/{mod,talk,deeds,drafts,issues}.rs` hold everything of GitHub in the cockpit.

## Design
- Words that look like a key are named before everybody sees them, and the button says Open anyway.
