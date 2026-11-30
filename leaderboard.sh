#!/bin/bash

set -ev

# source $HOME/.cargo/env
export PATH=$PATH:~/.cargo/bin:$GOROOT/bin

./aoc run --all --timeout 30

# Upload the content of leaderboard to the web.
surge leaderboard aoc2026.surge.sh

