#!/usr/bin/env bash
# RC-33.44: the same column, against the two product columns behind a reformer. See rc_33_light_column.sh for the steps and the log.
#
#   rc_33_light_column_reformer.sh OUT
exec env COLUMN=light_column_reformer bash "$(dirname "$0")/rc_33_light_column.sh" "$@"
