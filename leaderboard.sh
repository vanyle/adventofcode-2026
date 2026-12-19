#!/bin/bash

set -ev

# source $HOME/.cargo/env
export PATH=$PATH:~/.cargo/bin:$GOROOT/bin

status=0
./aoc run --all --timeout 30 || status=$?

# Upload the content of leaderboard to the web.
surge leaderboard aoc2026.surge.sh

exit $status

