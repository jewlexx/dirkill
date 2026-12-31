# DirKill

Fast, reliable and interactive directory deletion tool.

## Skipping directories

Use `--ignore-dir NAME` to skip a directory and its entire subtree during search.
Repeat the option to skip multiple names.

```sh
dirkill --dir ./projects --ignore-dir archive --ignore-dir cache
```

This finds `node_modules` under `./projects` while skipping directories named
exactly `archive` or `cache` at any depth. Ignored names take precedence over
`--target`. The option only affects search. Deleting a selected parent directory
still deletes everything inside it.

## TODO

- [ ] Publish to scoop and aur
- [X] Add tests
- [ ] Add warnings for dotfiles
- [ ] Add warnings for symlinks
- [ ] Remove possible places for panicking
- [x] Add sorting
