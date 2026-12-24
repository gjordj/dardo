#!/bin/sh
# What the crates of others are built from, in one word: while it is the same,
# there is nothing to build again. Our own version is no reason to, nor which of
# our crates needs which, and another way to build them is one.
{
  # What comes from somewhere has a source there, and ours has none. Git writes
  # the ends of the lines in another way on Windows.
  tr -d '\r' < Cargo.lock | awk 'BEGIN { RS = ""; ORS = "\n\n" } /\nsource = /'
  cat Cargo.toml .github/actions/*/action.yml | tr -d '\r' | grep -v -e '^version = ' -e '^#'
} | git hash-object --stdin
