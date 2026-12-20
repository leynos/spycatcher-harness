Feature: Stream replay modes
  Replay can re-emit parsed stream events or the recorded upstream bytes.

  Scenario: Raw-transcript mode replays the recorded bytes exactly
    Given a stream cassette whose raw transcript uses CRLF line endings and an event field
    And the replay harness uses the "raw_transcript" stream mode
    When a client requests the streamed chat completion
    Then the response status is 200
    And the response content type is text/event-stream
    And the response body equals the recorded raw transcript

  Scenario: Parsed-events mode remains the default
    Given a stream cassette whose raw transcript uses CRLF line endings and an event field
    And the replay harness uses the default stream mode
    When a client requests the streamed chat completion
    Then the response body equals the canonical serialization of the recorded events

  Scenario: Raw-transcript mode rejects a stream recording without a transcript
    Given a stream cassette whose raw transcript is empty but whose events are not
    And the replay harness uses the "raw_transcript" stream mode
    When a client requests the streamed chat completion twice
    Then both responses have status 501
    And both responses have error kind unsupported_stream
