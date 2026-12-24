#!/bin/sh
# What the crates of others are built from, in one word: while it is the same,
# there is nothing to build again. Our own version is no reason to, and another
# way to build them is one.
cat Cargo.toml Cargo.lock .github/actions/*/action.yml | grep -v '^version = ' | git hash-object --stdin
