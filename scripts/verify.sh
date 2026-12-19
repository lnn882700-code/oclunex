#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
python3 scripts/verify.py
sh scripts/offline.sh
