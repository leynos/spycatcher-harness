Feature: Harness CLI layered configuration

  Scenario: Replay precedence favours CLI over env and file
    Given a replay command with cassette name from_cli
    And config file sets replay cassette name to from_file
    And environment sets replay cassette name to from_env
    When the layered command configuration is loaded
    Then replay cassette name is from_cli

  Scenario: Record command merges cmds.record upstream values
    Given a record command with no CLI overrides
    And config file sets record upstream base URL to https://example.invalid/api
    When the layered command configuration is loaded
    Then record upstream base URL is https://example.invalid/api

  Scenario: Verify command merges cmds.verify cassette value
    Given a verify command with no CLI overrides
    And config file sets verify cassette name to verify_config
    When the layered command configuration is loaded
    Then verify cassette name is verify_config

  Scenario: Invalid environment value fails loading
    Given a replay command with no CLI overrides
    And environment sets replay listen to invalid value not-an-address
    When the layered command configuration is loaded
    Then command configuration loading fails with error containing address

  Scenario: Replay locale precedence favours CLI over env and file
    Given a replay command with locale en-CA
    And config file sets replay locale to en-GB
    And environment sets replay locale to en-AU
    When the layered command configuration is loaded
    Then replay locale is en-CA

  Scenario: Fallback locale is used when no explicit locale is configured
    Given a replay command with no CLI overrides
    And config file sets replay fallback locale to en-GB
    When the layered command configuration is loaded
    Then replay locale is unset
    And fallback locale is en-GB

  Scenario: Replay fallback locale precedence favours CLI over env and file
    Given a replay command with fallback locale en-CA
    And config file sets replay fallback locale to en-GB
    And environment sets replay fallback locale to en-AU
    When the layered command configuration is loaded
    Then fallback locale is en-CA

  Scenario: Invalid locale configuration fails loading
    Given a replay command with no CLI overrides
    And environment sets replay locale to not_a_locale
    When the layered command configuration is loaded
    Then command configuration loading fails with error containing not_a_locale

  Scenario: Command-line stream mode overrides the environment
    Given environment sets replay stream_mode to "raw_transcript"
    And the command line sets replay stream_mode to "parsed_events"
    When the layered command configuration is loaded
    Then replay stream_mode is "parsed_events"

  Scenario: File stream mode is used when no higher layer sets one
    Given config file sets replay stream_mode to "raw_transcript"
    When the layered command configuration is loaded
    Then replay stream_mode is "raw_transcript"

  Scenario: Environment stream mode overrides the configuration file
    Given config file sets replay stream_mode to "parsed_events"
    And environment sets replay stream_mode to "raw_transcript"
    When the layered command configuration is loaded
    Then replay stream_mode is "raw_transcript"

  Scenario: An invalid stream mode is rejected
    Given environment sets replay stream_mode to "verbatim"
    When the layered command configuration is loaded
    Then command configuration loading fails with error containing stream_mode
