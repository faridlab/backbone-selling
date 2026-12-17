#!/usr/bin/env bash
# Prepare an empty Postgres database for this module's database tests (tests/*.rs).
#
# The tests read the target from DATABASE_URL and never create or migrate anything themselves. The
# seam tests also drive the real accounting, inventory, billing and project modules (dev-dependencies),
# so those modules' schemas must exist in the same database. This script applies, in order, the
# `*.up.sql` migrations of selling and of those four crates, at the exact versions Cargo.lock pins,
# read from the local cargo registry (run `cargo fetch` first if a crate is missing).
#
# Usage:
#   createdb <name>   (or any empty database; a throwaway container is the safest target)
#   DATABASE_URL=postgresql://postgres:postgres@localhost:5433/backbone_selling bash scripts/prepare_test_db.sh
#
# Accounting's audit triggers call auditlog.capture_data_change(), which belongs to backbone-auditlog
# and is not a dependency of these tests; the script installs a no-op stand-in so the triggers
# can be created. No test reads the audit trail.
#
# backbone-project writes its enum casts unqualified (`'open'::task_status`), so the project schema
# must be on the database's search_path, as a composing service puts it. The script sets that as
# a database-level default, which new connections pick up.
#
# The role must be a superuser: tests/tenancy_posture_probe.rs creates and drops a login role.
# Needs `psql` on PATH. Refuses a database that already holds the selling schema; drop it and
# start again rather than apply a migration twice.
set -euo pipefail
cd "$(dirname "$0")/.."

: "${DATABASE_URL:?set DATABASE_URL to the empty database the tests will use}"
SIBLINGS=(accounting inventory billing project)

# Migrations announce every skipped DROP IF EXISTS; keep only warnings and errors.
export PGOPTIONS="${PGOPTIONS:-} -c client_min_messages=warning"

locked_version() {
  awk -v n="backbone-$1" '$0 == "name = \"" n "\"" { getline; gsub(/version = |"/, ""); print; exit }' Cargo.lock
}

crate_migrations() {
  local ver dir
  ver=$(locked_version "$1")
  [ -n "$ver" ] || { echo "backbone-$1 is not in Cargo.lock" >&2; exit 1; }
  dir=$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/"backbone-$1-$ver"/migrations 2>/dev/null | head -1 || true)
  [ -n "$dir" ] || { echo "backbone-$1 $ver is not in the cargo registry; run cargo fetch" >&2; exit 1; }
  echo "$dir"
}

apply_dir() {
  local label=$1 dir=$2 f
  echo "-> $label"
  for f in "$dir"/*.up.sql; do
    psql "$DATABASE_URL" -X -q -v ON_ERROR_STOP=1 -f "$f" >/dev/null \
      || { echo "failed: $f" >&2; exit 1; }
  done
}

if [ "$(psql "$DATABASE_URL" -X -Atc "SELECT count(*) FROM pg_namespace WHERE nspname = 'selling'")" != "0" ]; then
  echo "the selling schema already exists in this database; use an empty one" >&2
  exit 1
fi

# Resolve every directory before applying anything, so a missing crate fails early.
dirs=()
for m in "${SIBLINGS[@]}"; do dirs+=("$(crate_migrations "$m")"); done

apply_dir "selling" migrations
echo "-> auditlog stand-in"
psql "$DATABASE_URL" -X -q -v ON_ERROR_STOP=1 >/dev/null <<'SQL'
CREATE SCHEMA IF NOT EXISTS auditlog;
CREATE OR REPLACE FUNCTION auditlog.capture_data_change() RETURNS trigger
LANGUAGE plpgsql AS $$ BEGIN RETURN NULL; END $$;
SQL
i=0
for m in "${SIBLINGS[@]}"; do
  apply_dir "$m $(locked_version "$m")" "${dirs[$i]}"
  i=$((i + 1))
done
psql "$DATABASE_URL" -X -q -v ON_ERROR_STOP=1 >/dev/null <<'SQL'
DO $$ BEGIN
  EXECUTE format('ALTER DATABASE %I SET search_path TO public, project', current_database());
END $$;
SQL
echo "ready: run the tests with DATABASE_URL set to this database, --test-threads=1"
