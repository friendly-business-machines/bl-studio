#!/bin/sh
# For a trusted development machine with the pinned BLKit checkout and cached crates.
set -eu
exec cargo build --offline --lib --quiet
