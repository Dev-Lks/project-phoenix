# Anti-abuse parity: message send

Context: on 2026-11-29 and again on 2026-12-02 the account was restricted ("You violated the Community Guidelines", chat blocked) after about four short messages sent from Phoenix within ten seconds. The same burst from the official client does not trigger anything, so the server can tell the two clients apart. This file lists every difference found between Phoenix and the official desktop client (web build 679055 in the local cache, `web.b63d846b329d6470.js` and `19e87af7ba2ddf6a.js`), ranked by how likely it is to be the cause.

The official references come from the cached JS only. No request was sent and no live CDP capture of a send was made for this audit.

## Ranked differences

| # | Area | Official client | Phoenix before | Status |
|---|------|-----------------|----------------|--------|
| 1 | Body: `enforce_nonce` | Never sent. The string does not appear anywhere in the client JS. It is a bot library field (discord.js, discord.py). | `"enforce_nonce": true` on every message | Fixed: field removed |
| 2 | Body: `mobile_network_type` | Always first key: `{mobile_network_type: NetworkStore.getType(), ...message}` (`MessageQueue.handleSend`). The desktop value is `"unknown"` (`wY_.UNKNOWN`). | Missing | Fixed |
| 3 | Typing before each message | `TYPING_START_LOCAL` throttles `POST /channels/{id}/typing` at 0.8 × 10 s, but `MESSAGE_CREATE` with `optimistic` clears the throttle. Each new message in a burst is therefore preceded by its own typing request. | Throttle kept for 8 s across sends: messages 2 to 4 of a burst went out with no typing request | Fixed: the throttle is reset for the channel on every send |
| 4 | Send concurrency | `MessageQueue` (max 5) drains one request at a time and waits for the response before the next one, with `retry-after` on 429. | Concurrent POSTs allowed, only a 300 ms gap from `SendPacer` | Fixed: one send in flight per client, like the queue |
| 5 | Body: `tts`, `flags` | `tts: false` and `flags: 0` always present (`flags` defaults to 0 in `_sendMessage`). | Both omitted when false or zero | Fixed |
| 6 | Body: reply reference | `{guild_id, channel_id, message_id}` (`getSendMessageOptionsForReply`). `fail_if_not_exists` is never sent. | `fail_if_not_exists: false` added, no `guild_id` | Fixed: `fail_if_not_exists` removed, `guild_id` taken from the channel cache (omitted in DMs like `getGuildId() ?? void 0`), keys serialized as `guild_id, channel_id, message_id` |
| 7 | Body key order | `JSON.stringify` order: `mobile_network_type, content, nonce, tts, message_reference, allowed_mentions, flags, components, sticker_ids`. | `serde_json::Value` without `preserve_order` sorts keys alphabetically | Fixed for every send. Multipart is gone (see below), attachments are emitted in the `OW` key order |
| 8 | TLS fingerprint (JA3/JA4) | Chromium 152 BoringSSL ClientHello: GREASE, permuted extensions, Chrome cipher list, ALPS, compressed certificates. | rustls ClientHello: a different, well-known non-browser fingerprint | Needs a user decision (see below) |
| 9 | HTTP/2 fingerprint | Chromium SETTINGS values, window update and pseudo-header order `:method :authority :scheme :path`. | hyper/h2 defaults | Needs a user decision (see below) |
| 10 | Header order | Chromium order (sec-ch-ua first, then authorization, x-super-properties…). | `HeaderMap` insertion order, close but not identical. In HTTP/2 the names are lowercase on both sides. | Not changed (it only matters together with item 9) |
| 11 | `X-Context-Properties` on sends | Added when the send has an analytics location. Normal chat input sends likely have none, still to confirm on a live capture. | Not sent | To verify |
| 12 | Science events | The client posts `/science` batches around sends (`SEND_MESSAGE_ROUNDTRIP`, 10 % sampled, queue metrics). | Science only with release consent, never for agents | Low impact, not changed |

Checked and already identical: API path `/api/v9/channels/{id}/messages`, nonce format (snowflake from the current time, increment bits at zero), User-Agent, `X-Super-Properties` fields (same object and launch id for REST and gateway IDENTIFY, build number detected from the local install), `X-Discord-Locale`, `X-Discord-Timezone`, `X-Debug-Options: bugReporterEnabled`, `Referer`, `Origin` on non-GET, `Accept-Language`, `sec-ch-ua*`, `sec-fetch-*`, `priority`, cookies, `X-Failed-Requests` on retry.

## Attachments

The client never sends messages as `multipart/form-data` (`payload_json` and `files[n]` do not exist in the web build). Every attachment goes through the cloud upload flow (`CloudUploadItem`, `getUploadPayload`, `uploadFileWithResumption`):

1. One `POST /channels/{id}/attachments` per file, body `{"files":[{filename, file_size, id, is_clip, original_content_type}]}` in that key order. `id` comes from lodash `uniqueId()`, a process-wide counter starting at `"1"`. Clip fields are only set for clips.
2. One `PUT` of the whole file to `upload_url`, `Content-Type: application/octet-stream`, no auth header. `Content-Range` is only added when resuming after a failure.
3. `POST /channels/{id}/messages` with `attachments: [{id, description?, filename, uploaded_filename, is_spoiler?, duration_secs?, waveform?, original_content_type}]` (`OW`, `id` is the index as a string), placed after `flags`/`components`/`sticker_ids` in the message body.

Phoenix before: one `/attachments` request for all files with ids `0..n`, the file split into 4 MiB `PUT`s with `Content-Range`, attachment keys sorted alphabetically, and `send_message_with_files` / forum posts with files sent as multipart. Now: one request per file with a counter id, a single streamed `PUT` (progress is still reported per chunk), ordered keys, and both former multipart paths use the upload flow. The `multipart` reqwest feature is dropped.

## Other frequent writes

| Write | Official client | Phoenix before | Status |
|-------|-----------------|----------------|--------|
| Add reaction | `PUT /channels/{c}/messages/{m}/reactions/{name or name:id}/@me?location=Message&type=0`, no body | No query string, `:` encoded as `%3A` | Fixed |
| Remove own reaction | `DELETE …/reactions/{emoji}/0/@me?location=Message&burst=false` (`REACTION_WITH_TYPE`, `useTypeEndpoint: true`) | `DELETE …/reactions/{emoji}/@me` | Fixed |
| Remove someone's reaction | Same route with the user id | `…/{emoji}/{user}` | Fixed (REST and guarded write) |
| Ack | `POST …/messages/{m}/ack` body `{token, last_viewed, flags?}`, `last_viewed = ceil((now - discord epoch) / 1 day)` from `recordLastViewedTime` | `{"token": …}` only | Fixed (`flags` only sent by the client when the read state flags change, not sent) |
| Typing | `POST /channels/{c}/typing`, no body | No body and no `Content-Length` | Fixed: `Content-Length: 0` like Chromium for a body-less POST, PUT or PATCH |
| Edit | `PATCH /channels/{c}/messages/{m}` body `{content, allowed_mentions?, components?}` (`allowed_mentions` only when editing a reply whose author is not mentioned) | `{content}` | Same for normal edits. The reply case is not reproduced yet |
| Delete | `DELETE /channels/{c}/messages/{m}`, no body | Same | Identical |

## Tests

`crates/phoenix-api/src/rest/mod.rs`:
- `text_message_matches_client_body`: exact bytes of a plain message.
- `reply_body_matches_client_order`: exact bytes of a reply without mention.
- `client_never_sends_enforce_nonce`: no `enforce_nonce`, and the nonce is a snowflake for the current time.
- `guild_reply_reference_matches_get_send_message_options_for_reply`: exact bytes of a guild reply.
- `frequent_writes_match_the_client_routes`: reaction add and remove routes.
- `ack_cycles_the_token_like_the_client`: exact ack body.

`crates/phoenix-api/src/rest/uploads.rs`:
- `slots_body_matches_the_client`: exact bytes of one `/attachments` request, counter ids.
- `message_attachment_keys_follow_the_client_order`: exact bytes of a message with an attachment.
- `upload_flow_order_headers_and_bodies`: one slot request, one PUT without range, then the message.
- `typing_and_delete_match_the_client_requests`: raw request lines and headers.

`crates/phoenix-discord/src/lib.rs`: `sending_resets_the_typing_throttle_like_the_client`.

## Decision needed: TLS and HTTP/2 fingerprint

Even with an identical JSON body, Discord's edge (Cloudflare) sees a rustls ClientHello and hyper's HTTP/2 settings, which no official client produces. Options:

1. Keep rustls. Nothing changes, the fingerprint stays different.
2. Use a BoringSSL-based client that imitates Chrome (for example `rquest`/`wreq` with a Chrome 152 profile). This gives a matching JA3/JA4 and HTTP/2 fingerprint. It adds a C dependency (BoringSSL, cmake) and makes the build heavier.
3. Send REST requests through the Chromium network stack (embedded CEF or a helper process). This is the closest match and by far the heaviest option.

Option 2 is the realistic one if the user wants this closed. Nothing is implemented until the user decides.
