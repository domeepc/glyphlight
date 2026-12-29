# Dependencies

A new crate needs a reason that a few lines of code cannot meet. Before any code of a new or updated one is built:

1. Add it in a scratch copy of the crate, with the exact features to be used, and run `cargo fetch` there. Nothing from
   it runs yet.
2. `tools/vet.sh <scratch>/Cargo.lock` must pass. Read by eye whatever it lists that is new.
3. Check on crates.io that name, owner, age and downloads are those of the real project, and compare its source with
   the commit in `.cargo_vcs_info.json`.
4. Only then change `Cargo.toml`, and commit that same `Cargo.lock`.

An advisory may be accepted only in `tools/vet.sh`, with the reason it cannot reach us. Never call parry's mesh
intersection: it is what the accepted `heapless` advisories rest on.
