//! Step definitions for environment-layered CLI configuration scenarios.
//!
//! These steps share the CLI layering scenario state, but live in their own
//! module to keep each file within the repository's size limit.

use rstest_bdd_macros::given;

use super::{CliLayeringWorld, cli_layering_helpers::*};

#[given("environment sets replay cassette name to {cassette_name}")]
fn env_sets_replay_cassette_name(cli_layering_world: &CliLayeringWorld, cassette_name: String) {
    let cassette_name_value = trim_surrounding_quotes(&cassette_name);
    push_env(
        cli_layering_world,
        "SPYCATCHER_HARNESS_CMDS_REPLAY_CASSETTE_NAME",
        &cassette_name_value,
    );
}

#[given("environment sets replay locale to {locale}")]
fn env_sets_replay_locale(cli_layering_world: &CliLayeringWorld, locale: String) {
    let locale_value = trim_surrounding_quotes(&locale);
    push_env(
        cli_layering_world,
        "SPYCATCHER_HARNESS_CMDS_REPLAY_LOCALIZATION__LOCALE",
        &locale_value,
    );
}

#[given("environment sets replay fallback locale to {fallback_locale}")]
fn env_sets_replay_fallback_locale(cli_layering_world: &CliLayeringWorld, fallback_locale: String) {
    let fallback_locale_value = trim_surrounding_quotes(&fallback_locale);
    push_env(
        cli_layering_world,
        "SPYCATCHER_HARNESS_CMDS_REPLAY_LOCALIZATION__FALLBACK_LOCALE",
        &fallback_locale_value,
    );
}

#[given("environment sets replay listen to invalid value {listen}")]
fn env_sets_invalid_replay_listen(cli_layering_world: &CliLayeringWorld, listen: String) {
    let listen_value = trim_surrounding_quotes(&listen);
    push_env(
        cli_layering_world,
        "SPYCATCHER_HARNESS_CMDS_REPLAY_LISTEN",
        &listen_value,
    );
}
