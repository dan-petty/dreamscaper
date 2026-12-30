# Tasks

## 1. Documents

- [x] 1.1 Remove the two text drawings
  - Verification: `$ grep -cE '^[ +|v-]*\+-{4}' README.md docs/architecture.md` prints 0 for each file
- [x] 1.2 Write the nine headings with no emoji
  - Verification: `$ grep -cP '^#+ [^\x00-\x7F]' README.md` prints 0
