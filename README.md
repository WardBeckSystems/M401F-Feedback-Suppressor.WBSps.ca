# M401F-Feedback-Suppressor.WBSps.ca

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M401F Feedback Suppressor

```mermaid
flowchart LR
    M401F__input(["INPUT"])
    M401F__chain_on{{"CHAIN ON"}}
    M401F__pre_gain[/"PRE GAIN"\]
    M401F__drive_in["DRIVE IN"]
    M401F__in_switch{{"IN"}}
    M401F__notches["12 NOTCHES"]
    M401F__mono(("MONO SUM"))
    M401F__spectrum["FFT"]
    M401F__peaks>"PEAK PICKER"]
    M401F__tracker>"GROWTH TRACKER"]
    M401F__allocator[["NOTCH ALLOCATOR"]]
    M401F__release[["RELEASE / CLEAR"]]
    M401F__meter>"HOWL DISPLAY"]
    M401F__drive_out["DRIVE OUT"]
    M401F__trim_out[/"OUTPUT TRIM"\]
    M401F__output(["OUTPUT"])
    M401F__input --> M401F__chain_on
    M401F__chain_on --> M401F__pre_gain
    M401F__pre_gain --> M401F__drive_in
    M401F__drive_in --> M401F__in_switch
    M401F__in_switch --> M401F__notches
    M401F__notches --> M401F__mono
    M401F__mono --> M401F__spectrum
    M401F__spectrum --> M401F__peaks
    M401F__peaks --> M401F__tracker
    M401F__tracker -.-> M401F__allocator
    M401F__tracker -.-> M401F__meter
    M401F__allocator -.-> M401F__notches
    M401F__release -.-> M401F__notches
    M401F__notches --> M401F__drive_out
    M401F__drive_out --> M401F__trim_out
    M401F__trim_out --> M401F__output
    M401F__chain_on --> M401F__output
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M401F Feedback Suppressor** | FINDS EACH HOWL AND NOTCHES IT | [#echo-2](https://xtm.wbsps.ca/#echo-2) | new; from [M401](https://github.com/WardBeckSystems/MODULES.METER.M401-Noise-Suppressor) | [wbs-feedback-suppressor](https://github.com/WardBeckSystems/M401F-Feedback-Suppressor.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The **M401F Feedback Suppressor** (2026|59) finds each howl and puts a narrow notch on it. It is in the M401 Noise
Suppressor family.

- Use it for a venue PA (Public Address), a press room, a studio audience, a talkback loudspeaker or a presenter's wedge.
- The XTM (Ward-Beck XTM console) shows ten of them in FILTERS → ECHO, the second bucket.

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M401F Feedback Suppressor

#### What it is for

The M401F finds a howl from a loudspeaker and a microphone and removes it with a narrow notch. Use it on a microphone that is near its loudspeaker.

#### How it works

The Audio Tap runs the M401F as an insert on one flow of 1 to 64 channels. The result goes into a new flow, named after the source with .FeedbackFree at the end; the source flow does not change. The module looks for a tone that grows fast above the others, then puts a notch on it. Eight notches are dynamic and go away after 30 s without a howl. Four notches are static and stay until you clear them. The module adds no delay.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **RECEIVER** | In the drawer under the bottom screw. Selects the flow that the module takes. The drawer also shows the name of the output flow, which ends in .FeedbackFree, and the level bars. The IN bars are above and the OUT bars are below, one bar for each channel. |
| 2 | **Frequency screen** | Shows the frequency of the last howl, in Hz. |
| 3 | **NOTCHES** | Eight green lamps. Each lights while a dynamic notch works. |
| 4 | **STATIC** | Four amber lamps. Each lights while a static notch works. |
| 5 | **DEPTH** | Sets how deep a new notch is, from 6 to 18 dB. It starts at 12 dB. A howl that comes back makes its notch 3 dB deeper. |
| 6 | **WIDTH** | Sets how wide a notch is, from 1/10 to 1/80 octave. It starts at 1/20. |
| 7 | **SENS** | Sets how far a tone must stand out before the module calls it a howl, from 6 to 24 dB. It starts at 12 dB. A lower value reacts sooner. |
| 8 | **HOWL** | The red lamp lights for one second when the module catches a howl. |
| 9 | **SETUP** | While this yellow key is in, new howls go to the static notches. It starts out. |
| 10 | **CLEAR** | Removes the dynamic notches. With SETUP in, it removes all notches. |
| 11 | **IN lamp** | The red lamp lights while the module is in. |
| 12 | **FBS** | The red key puts the module in or out. It starts in. When it is out, the sound goes straight through. |

#### How to set the module at a sound check

1. Push the bottom screw, pick the microphone at RECEIVER, then push the screw again.
2. Send the .FeedbackFree flow to the loudspeaker.
3. Push FBS until the IN lamp lights, then push SETUP in.
4. Turn the loudspeaker level up slowly until it howls.
5. Wait until HOWL lights and the howl stops, then repeat.
6. Push SETUP out.

**Result:** The amber lamps show the static notches for the tones of this room.

#### How to remove old notches after a move

1. Push SETUP in.
2. Push CLEAR.
3. Push SETUP out.
4. Do the sound check again.

**Result:** All notch lamps are out, and the module starts again for the new place.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The module puts notches on music. | SENS is low, and a long note looks like a howl. | Turn SENS up, then push CLEAR. |
| The howl comes back again and again. | The loudspeaker level is too high for the place. | Turn the level down, or move the microphone away from the loudspeaker. |
| The loudspeaker still howls. | The loudspeaker gets the source flow, not the output of the module. | Pick the .FeedbackFree flow at the feed of the loudspeaker. |
| The face is dark and nothing moves. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

#### Good to know

- When all eight dynamic notches work, a new howl takes the place of the oldest one.
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M401F Feedback Suppressor" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: ECHO in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M401F for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#echo-2](https://xtm.wbsps.ca/#echo-2). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the microphone at RECEIVER.
3. PUSH the screw again to close it.
4. PICK .FeedbackFree at an M470W HEADPHONE.
5. PUSH LISTEN at that M470W.
6. TURN its knob up until it rings.
7. WATCH HOWL light. A notch stops the ring.
<!-- /made:use -->

1. At RECEIVER, pick the flow that feeds the loudspeaker.
2. Send the output, `<source>.FeedbackFree`, to the loudspeaker in place of that flow.
3. At the sound check, push SETUP.
4. Raise the microphones until the room rings, one ring at a time. A maximum of four howls go to the STATIC notches.
5. Push SETUP again before the show.

The STATIC notches stay after a restart. After SETUP is off, each new howl uses one of the eight dynamic notches.
A dynamic notch is released after 30 seconds with no howl.

## Controls

| Control | What it does |
|---|---|
| screen (red dot matrix) | where the last howl was caught, in Hz |
| NOTCHES | twelve lamps: two rows of dynamic notches (1 … 8, each lets go after 30 s), the last row the four STATIC ones |
| HOWL | a howl caught in the last second |
| DEPTH | how far a new notch goes down, 6 … 18 dB (12); a howl that comes back inside a notch deepens it 3 dB, to 18 |
| WIDTH | how narrow a notch is, 1/10 … 1/80 octave (1/20) |
| SENS | how far a peak must stand over its neighbours to be followed, 6 … 24 dB (12) |
| SETUP | held at sound check: the howls caught go to the four static notches (kept with the settings) while one is free |
| CLEAR | forgets the dynamic notches; with SETUP lit, the static ones too |
| IN | in or out (out: straight through) |

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M401F | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M401F | out | `wbs-rack-m401f`, named `<source>.FeedbackFree` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m401f/depth_db` is `GetRacksM401fDepthDb` and `SetRacksM401fDepthDb`; by OSC, the address `/racks/m401f/depth_db`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M401F.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M401F",
  "module": "M401F",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "setup": false,
    "depth_db": 12,
    "width": 20,
    "sens_db": 12,
    "clear": false,
    "fixed": [],
    "pre_gain_db": 0,
    "…": "3 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M401F","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M401F","settings":{"depth_db":12}}'
curl -s localhost:8467/api/racks -d '{"id":"M401F","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m401f/on` | M401F · IN | bool | true, false | – | – | get, set |
| `racks/m401f/insert` | M401F · INSERT | bool | true, false | – | – | get, set |
| `racks/m401f/setup` | M401F · SETUP | bool | true, false | – | – | get, set |
| `racks/m401f/depth_db` | M401F · DEPTH | number | 6 … 18 | dB | 0.5 | get, set |
| `racks/m401f/width` | M401F · WIDTH | number | 10 … 80 | 1/oct | 1 | get, set |
| `racks/m401f/sens_db` | M401F · SENS | number | 6 … 24 | dB | 0.5 | get, set |
| `racks/m401f/clear` | M401F · CLEAR | action | – | – | – | fire |
| `racks/m401f/pre_gain_db` | M401F · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m401f/pre_drive` | M401F · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m401f/out_drive` | M401F · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m401f/out_db` | M401F · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-feedback-suppressor`](https://github.com/WardBeckSystems/M401F-Feedback-Suppressor.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `struct M401F` | The M401F Feedback Suppressor: one instance for each flow, with its settings, its twelve notches and its detector. |
| `fn new() -> M401F` (`M401F`) | Makes a suppressor, IN lit, with the defaults: DEPTH 12 decibels, WIDTH 1/20 octave, SENS 12 decibels, no notch. |
| `fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]])` (`M401F`) | Processes one block in place: `channels` is one slice a channel (planar); the same notches go on every channel. |
| `fn settings(&self) -> Value` (`M401F`) | Gives the settings to save, as JSON (JavaScript Object Notation): `insert`, `setup`, `depth_db`, `width`, `sens_db` and `fixed` (the static notches). |
| `fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String>` (`M401F`) | Changes the settings that `changes` names. |
| `fn meters(&self) -> Value` (`M401F`) | Gives the lamps and the screen, as JSON: `howl`, `last_hz`, `count`, `notches` and `n1` … `n12`. |

Insert id: `M401F`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `lamp`, `setup`, `howl`, `last_hz`, `count`, `notches`, `n1`, `n2`, `n3`, `n4`, `n5`, `n6`, `n7`, `n8`, `n9`, `n10`, `n11`, `n12`.

### Face

| Export | File | What it is |
|---|---|---|
| `const M401F` | [web/M401F.ts](web/M401F.ts) | – |
| `const makeFeedbackSuppressorFaces` | [web/M401F.ts](web/M401F.ts) | The M401Fs of a bucket (ids M401F, M401F.2 …). |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `depth_db`, `width`, `sens_db`, `setup`, `clear`, `insert`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-ir-cols`, `data-ir-screen`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-feedback-suppressor = { git = "https://github.com/WardBeckSystems/M401F-Feedback-Suppressor.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! A tone that grows as a howl does: the M401F finds it and puts a notch on it.
use serde_json::json;
use wbs_feedback_suppressor::M401F;

fn main() {
    let mut suppressor = M401F::new();
    suppressor.set(json!({"depth_db": 12.0, "sens_db": 12.0}).as_object().unwrap()).unwrap();
    // one second at 48 kilohertz, 2 kilohertz, 60 decibels louder at its end than at its start
    let mut samples: Vec<f32> = (0..48000).map(|sample_index| sample_index as f32 / 48000.0).map(|seconds| 0.0005 * 1000f32.powf(seconds) * (seconds * 2000.0 * std::f32::consts::TAU).sin()).collect();
    for block in samples.chunks_mut(480) {
        suppressor.process(48000, &mut [block]); // one slice for each channel
    }
    let meters = suppressor.meters();
    println!("a howl at {} hertz, {} notch(es)", meters["last_hz"], meters["count"]);
    assert!(meters["count"].as_u64() >= Some(1) && (meters["last_hz"].as_f64().unwrap() - 2000.0).abs() < 10.0);
}
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-feedback-suppressor` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M401F` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a face**: the XTM mounts this repo as `Feedback-Suppressor.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder.
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Feedback-Suppressor.WBSps.ca
```
<!-- /made:test -->

## How it hears a howl

- The detector mixes the channels of the output. It reads a frame of 4096 points each 2048 samples.
- It follows a spectral peak that is SENS above its neighbours and above −70 dBFS.
- A peak is a howl when it grows by 0.5 dB or more in three frames in a row.
- A steady tone does not grow. The start of a note grows for a maximum of two frames. Thus music gets no notch.
- The notches are peaking filters, the same on each channel. They add no delay.

## MIDI 2.0

The draft profile is in [midi/README.md](midi/README.md) and [midi/profile.json](midi/profile.json). `tools/midi2_profiles.py` writes these files. Do not edit them.

- The profile identifier is `7D 00 00 13 01` (bucket CONTROL, 19). `7D` is the development manufacturer identifier.
- The parameters of this module start with `racks/m401f/`.
- The profile also lists the parameters of the other inserts, because all inserts use the `racks` plugin.

## Install and deploy

- **Tap:** download a release of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap). As an alternative, build it in its folder with `cargo build --release`.
- **Tap on Linux:** `linux/install.sh` installs the build as a user service. The Tap README gives the Windows and macOS steps.
- **DSP (Digital Signal Processing):** Ward-Beck-Plugin-Core takes this crate by its git URL. Build the Tap again to get a change.
- **Local build:** in a WBSps.ca checkout, `.cargo/config.toml` uses the clone in the Tap's `modules/Feedback-Suppressor.WBSps.ca/`.
- **Face:** this repository is a submodule of [XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca). Commit here first. Then update the submodule pointer in the XTM.
- **Check:** in the XTM folder, run `node tools/module-test.mjs Feedback-Suppressor.WBSps.ca`.
- **Publish (maintainer only):** in the XTM folder, run `tools/deploy-window.sh "<short description>"`. This command builds the site, uploads it, commits and pushes.

## Where the code is

This repository holds the two parts: the DSP (Digital Signal Processing), Rust in [`rust/`](rust/Cargo.toml) (crate `wbs-feedback-suppressor`,
`cargo test` there: the feedback loop and the music tests), and the face, [`web/M401F.ts`](web/M401F.ts).
[Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core) takes the crate by git URL and wraps it
as an insert (`inserts/src/repo_modules.rs`, golden file `inserts/tests/golden/M401F.json`); the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) runs it as a bucket module (`apps/racks`,
`/api/racks`, id `M401F` … `M401F.10`), where this repo is a submodule too (`modules/`). The bucket is assembled in
[Echo.WBSps.ca](https://github.com/WardBeckSystems/M705E-Echo.WBSps.ca) and drawn by the XTM's `src/modules/insert-rack.ts`.

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
