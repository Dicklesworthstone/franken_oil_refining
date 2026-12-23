#!/usr/bin/env bash
# RC-33.43: the same column, against a debutanizer in its test run. See rc_33_light_column.sh for the steps and the log.
#
#   rc_33_light_column_second.sh OUT
exec env COLUMN=light_column_second bash "$(dirname "$0")/rc_33_light_column.sh" "$@"
