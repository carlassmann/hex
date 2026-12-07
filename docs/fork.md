# Fork: remote transcription, remote devices, and Transcribe again

This fork's Labs, moved here from the feature map upstream removed (#3177).

## Labs rows

```ts
├── Transcribe again in transforms no labs.transcribe_again (every OS)
│                                        a dictation's transformations get context.transcript (model, language,
│                                        duration, heardSpeech) and transcribeAgain({ model, language }), and run on an
│                                        empty transcript that held speech (see Features below)
├── Remote devices  no    labs.remote_devices (every OS)
│                                        this Hex pairs devices (`hex remote pair`, a QR in the card) and transcribes
│                                        their dictations with its model and Modes; serving starts when Hex starts
├── Remote transcription no labs.remote_transcription (macOS) dictations go to the paired Hex, which transcribes them and runs its Modes; meeting chunks and Annotate words go there raw; this Mac transcribes when it can't be reached
```

## Details

Remote transcription (`remote-transcription`, macOS only): for sharing one
model and one Output pipeline between a Mac, a phone, and the machine that
serves them (`hex remote pair` there, `local_api::remote`). `hex remote
connect <address> <code>` (every OS) trades that machine's one-time code for a
device token in `remote-client.json` (0600, never `settings.json`); `hex remote
disconnect` forgets it and `hex remote send <wav> [--app <name>]` sends a file
and prints the text. With the lab on and a connection saved:

```ts
Hex starts with the lab on and a connection -> no speech model loads
Hotkey capture             -> no live stream (lab on, asked at capture start)
Paste or Print dictation finishes
└── inference worker       -> POST /remote/dictations?progress=1 (WAV, X-Hex-Application: frontmost app)
    ├── done               -> its text pastes; History raw is its transcript; no local Modes or transformations
    │                         (the serving Hex ran its Modes and its own hex.config.ts transformations)
    └── failed, unreachable, or past 30 s (+10 s per minute of audio)
                           -> this Mac's model loads (first time) and transcribes the clip, then its Modes
```

On the serving machine, a paired device's clip waits (at most 20 s) while
someone dictates there, so the machine's own dictation never queues behind it
(`local_api/remote/timed.rs`). A managed `DisableLabs` stops serving devices
and ignores the mirrored settings copy.

Meeting chunks and Annotate words go to the same machine, raw:

```ts
Meeting chunk with speech (`ChunkModel::transcribe`, meeting/transcript.rs)
Annotate words, per 30 s chunk (`parakeet::transcribe_with_words`)
└── POST /remote/transcriptions (WAV) -> its raw transcript with segment and word times, no Modes
    └── failed or unreachable (5 s connect, 30 s total)
                           -> this Mac transcribes (its model loads the first time),
                              and stays local for 60 s before trying again
```

So a fallback's text matches what the other Hex would make, the Mac keeps a
read-only copy of its Modes, vocabulary, and boost (`GET /remote/settings`,
[remote/settings.rs](../src/remote/settings.rs), `remote-settings.json`
0600, refreshed on connect and every 5 min while the lab is on):

```ts
lab on and the copy is the connected machine's -> AppSettings::apply_runtime uses its Modes,
                                                   vocabulary, and boost; settings.json untouched
lab off, disconnected, or no copy yet           -> this Mac's own
models differ                                   -> Labs' connection row says which, in the warning colour
```

The model is not copied (it may not be installed here) and transformation
scripts are not either: a Mode naming one this Mac's `hex.config.ts` lacks
keeps its input, as any failed transformation does. Checks:
`served_settings_read_back_the_same` in remote/settings.rs.

While the lab is on and the copy is the connected machine's, those
settings are edited there, not here
([rune_ui/remote/edit.rs](../src/rune_ui/remote/edit.rs)):

```ts
Output pane, Vocabulary sheet, vocabulary boost
├── shows the copy, under "Editing <machine>'s steps"; Open file is hidden
└── an edit -> shown at once; settings.json keeps this Mac's own values
    └── one worker sends it as hex commands: POST /remote/control
        (dictation_processing.default_mode / .modes, vocabulary_boost,
        vocabulary add/remove), then reads the copy again
        └── refused or unreachable -> the window's error, and the copy shows again
hex settings get|set|apply (dictation_processing*, vocabulary_boost) and hex vocabulary
└── the local API's /control forwards them the same way; replies end "(on <machine>)",
    an unreachable machine answers remote-unreachable
Edit with agent / Fix this -> the prompt says the steps live on <machine> and to
                              change them with those hex commands
lab off -> the window shows this Mac's own again
```

The serving machine refuses every other command (403) and runs these
through its control host, as a local `hex` command would
(`local_api/remote/edits.rs`). Checks: `vocabulary_edits_become_removes_then_adds`,
`changed_steps_are_set_whole`, and
`the_window_edits_the_mirror_and_saves_this_macs_own` in remote/edit.rs;
the `mac-output-remote` scene.

The serving machine runs each clip, once any dictation there is done (at
most 20 s), as one foreground request on its dictation engine (`local_api/remote/timed.rs`), refuses clips over 60 s
(413), and answers 503 without an engine. It does not journal them.

The gate, `remote::client::active()`, is read as each dictation is submitted
(`DictationWorker::submit` in [parakeet.rs](../src/parakeet.rs)); raw
dictations and the local API's host audio stay local. The serving machine
journals these like a phone's dictations (`HEX_REMOTE_JOURNAL`). Checks:
`remote_transcription_is_its_own_bit_and_off_by_default` in
[labs.rs](../src/labs.rs); the WAV, header, and progress-line tests in
[remote/client.rs](../src/remote/client.rs). Observed: `hex remote connect`
and `hex remote send` from Linux against a Linux Hex over its tailnet HTTPS
address (a 2 s clip in about 1 s, 30 s in about 5.5 s, journaled with the
`--app` name). Observed on a Mac
(c2b001d9, unbundled release binary): `hex remote send` (8.8 s clip in about
1.7 s), `hex dictation stop --print` and a paste into TextEdit with cshed's
text (History profile `remote: cshed`), and the fallback with an unreachable
address; with the lab on Hex started without loading a model (159 MB
resident against 284 MB) and the fallback loaded it once. Not yet observed:
the skipped live stream of a shortcut dictation, and meetings or Annotate
over `/remote/transcriptions`.

Remote devices (`remote-devices`, every OS, off by default) gates serving:
the local API opens the remote listener only with the lab on and serving
enabled (`labs::remote_devices`, read as it starts), and `hex remote pair`
refuses while it is off. `devices`, `revoke`, and `disable` still work, so a
device can be unpaired with the lab off. Checks:
`every_route_but_pairing_refuses_a_request_without_a_device_token` in
[local_api/remote.rs](../src/local_api/remote.rs),
`a_paired_device_edits_only_the_mirrored_settings` in
[remote/settings.rs](../src/remote/settings.rs), and
`a_pairing_code_works_once_and_its_device_can_be_revoked` in
[remote/pairing.rs](../src/remote/pairing.rs).

Remote machines in the window
([rune_ui/remote.rs](../src/rune_ui/remote.rs)), read only by a live window
while Labs or Output shows, with the devices read again every 3 s:

```ts
Labs › Remote transcription on (macOS)
├── not connected  -> Connect to: address or pasted pair link + code -> Connect (off the UI thread)
└── connected      -> Sends to <machine> (its URL) · Disconnect
Labs › Remote devices on (every OS), in its card
├── Pair a device  -> serving on (restart note if it was off), one-time code, address
│                     (Tailscale name looked up off the UI thread), QR of the pair link · Done
└── each paired device -> Revoke
Output, lab on and connected -> "<machine> runs these steps" note
```

Checks: `a_pasted_pair_link_carries_the_address_and_code`, the
`mac-labs-remote` scene (its connection row renders only in macOS builds),
and `mac-labs-link`'s goldens. Observed: the scene's QR decodes with
`zbarimg` in both appearances. Not yet observed: connecting, pairing, and
revoking from a live window.

- Transcribe again in transforms (`transcribe-again`, every OS; off by
  default, `labs.transcribe_again`): a spoken dictation's transformations
  get `context.transcript` (`model`, `language`, `duration`, `heardSpeech`)
  and `transcript.transcribeAgain({ model, language })`, which hears the same
  audio with another installed speech model. The gate is where the clip is
  kept: `HeardClip::keep` ([dictation/heard.rs](../src/dictation/heard.rs))
  copies the 16 kHz samples only while `labs::transcribe_again()` is on and a
  custom transformation is selected, at the macOS `parakeet::submit`, the
  Linux and Windows capture finishes, and remote dictations
  (`local_api::remote`). Without a clip `context.transcript` is absent and the
  `hex:io` `transcribe` op refuses.

  ```ts
  Dictation finished, lab on, custom transformation selected
  ├── clip kept in memory (never written), shared with the transform call
  ├── transcript empty
  │   ├── speech detector heard speech -> processing runs, transforms get text ""
  │   └── no speech (or no detector)   -> discarded quietly, as before
  └── transformation calls transcribeAgain
      ├── unknown model / missing language / not installed -> rejects, nothing loads
      ├── 4th call in one transform call               -> rejects ("at most 3 times")
      ├── dictation capturing or transcribing          -> waits for it first
      └── transcription::service::transcribe_once      -> the engine's model when it matches, else a
                                                         separate load; trimmed text resolves
  Final text empty -> pastes nothing
  ```

  The transform's stop (timeout, settle) cancels a waiting or running call.
  At most one call runs at a time across Hex. A config that mentions
  `transcribeAgain` gets the 30 s default timeout. Not covered: programmatic
  `/dictations` and typed text (no clip), and the remote path's per-piece
  rewrites (`rewrite_rest`). `heardSpeech` is false without the speech
  detector. Checks: the tests in [dictation/heard.rs](../src/dictation/heard.rs)
  (context, uninstalled model, language fallback, a dictation arriving first,
  cancellation, the gate) and
  [tests/transcribe_again.rs](../src/personal_commands/tests/transcribe_again.rs)
  (real scripts against a fake transcriber: context, empty transcript, the
  per-call bound, the timeout default, the Modes stage on an empty
  transcript); `transcribe_again_is_its_own_bit_and_off_by_default` in
  [labs.rs](../src/labs.rs). Linux and Windows listeners compile only in
  CI. Not yet observed: a real dictation with the lab on and a real second
  model.
