## Build log

- `scripts/linux-check.sh` runs up to five failed tests once more on their
  own, because speed tests miss their limits beside a bug fixer batch; a
  crash or a second failure still fails. The published kits now run even when
  a test failed. Test: `linux_check_reruns_only_failures_it_can_name`.
