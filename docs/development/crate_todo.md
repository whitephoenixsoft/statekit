# CRATE ACTIONS NEEDED

```bash
cargo fmt --check
cargo clippy -all-targets --all-features -- -D warnings
cargo test
cargo doc --no-deps
cargo package --list
cargo publish --dry-run
cargo publish
#git tag v<version>
git flow release finish <version>
git checkout main && git push 
git checkout develop && git push
git push origin --all-tags
```

