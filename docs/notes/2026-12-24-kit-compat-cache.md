## Build log

- Published kits check (`scripts/kit-compat.sh`): CI's build cache could
  leave the kit downloads as empty folders. Git then used this repository
  instead, every kit came out empty, and the check blamed the pull request.
  Downloads now live in `development/kit-corpus`, a damaged one is fetched
  again, and a download without a `kit.toml` stops the check and says so.
