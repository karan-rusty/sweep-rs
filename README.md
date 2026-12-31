# sweep

finds old build folders ("target/", "node_modules/", ".venv/"), show how big and old they are, and deletes the one u pick. linux only

## build

```
cargo build --release
```

options:

```
sweep ~/projects --older-than 30  # only stuff not used for 30 days
sweep ~/projects --dry-run        # pick, but delete nothing
```
```
```
```
