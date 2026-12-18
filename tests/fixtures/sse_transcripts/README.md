# SSE transcript fixtures

Each `.sse` file is a recorded upstream Server-Sent Events body, byte for byte.
`.gitattributes` marks the directory `-text` so Git never normalizes a carriage
return; a replayed transcript must equal the file exactly.

| Fixture                             | What it pins                                                                               |
| ----------------------------------- | ------------------------------------------------------------------------------------------ |
| `openai_lf.sse`                     | OpenAI-style LF stream with a usage-bearing final chunk and `data: [DONE]`.                |
| `openrouter_comments.sse`           | `: OPENROUTER PROCESSING` comments around data chunks, including a mid-stream error chunk. |
| `crlf_event_field.sse`              | CRLF line endings, `event:` fields, and `data:` with no following space.                   |
| `cr_only.sse`                       | Lone-CR line endings throughout, including the blank lines.                                |
| `multiline_interleaved_comment.sse` | Two `data` lines in one event with a comment between them.                                 |
| `sticky_id.sse`                     | An `id:` field, then a comment block, then further data.                                   |
| `bom.sse`                           | A leading UTF-8 byte-order mark inside the first data line.                                |
| `unicode_separators.sse`            | JSON strings containing U+2028 and U+0085.                                                 |
| `content_without_done.sse`          | Content that ends at HTTP EOF, with no `data: [DONE]` sentinel.                            |
| `done_without_content.sse`          | A `data: [DONE]` sentinel and nothing else.                                                |

`large.sse` is generated at test time so the repository does not carry a
megabyte of repetitive bytes; see `tests/sse_client_compat.rs`.
