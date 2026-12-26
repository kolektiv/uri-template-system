# Environment

data_home := env_var_or_default("XDG_DATA_HOME", "~/.data")
test_features := env_var_or_default("TEST", "default")

# Cargo (Project)

project_name := file_name(justfile_directory())

doc *args:
    #!/usr/bin/env bash
    cargo doc -p uri-template-system --no-deps {{args}}

test *args:
    #!/usr/bin/env bash
    cargo test --features {{test_features}} {{args}}

# Everything CI's check job runs, in the same order

check:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo fmt --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
    cargo test --workspace --locked

# Criterion (Benches)

criterion_home := data_home/"criterion"/project_name
criterion_cmd := "cargo bench -p uri-template-system-tests"

compare *args:
    #!/usr/bin/env bash
    CRITERION_HOME={{criterion_home}}/comparison {{criterion_cmd}} --features {{test_features}} --bench comparison -- --verbose {{args}}


optimise *args:
    #!/usr/bin/env bash
    CRITERION_HOME={{criterion_home}}/optimisation {{criterion_cmd}} --bench optimisation -- --verbose {{args}}


# Release

release *args:
    #!/usr/bin/env bash
    cargo release --dependent-version upgrade {{args}}