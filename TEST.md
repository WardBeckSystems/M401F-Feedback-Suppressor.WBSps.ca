# Test: M401F Feedback Suppressor

## Automated

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

DSP: `cargo test` in [`rust/`](rust/Cargo.toml) runs

- a simulated feedback loop (10 ms back to its input through two room resonances, the loop gain rising from −6 dB to
  +3 dB over unity in 6 s and held 6 s): held under 0 dBFS (it holds at about −47 dBFS) with at most three notches, one
  on the 2500 Hz resonance; the same loop without the M401F howls past full scale;
- a sustained 1 kHz sine of music for 10 s: no notch;
- the static notches: 12 dB down at their frequency, kept in the settings, CLEAR keeps them unless SETUP is lit;
- in Ward-Beck-Plugin-Core (`cargo test -p wbs-inserts`), the insert's golden file `inserts/tests/golden/M401F.json`.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs Feedback-Suppressor.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the DSP tests, the XTM opened headless on
FILTERS → ECHO (ten M401F with their screens), and `/api/racks` when the Tap answers.

## By hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM, FILTERS → ECHO, the second bucket.

1. On an M401F pick the flow that feeds a loudspeaker on the RECEIVER, and send `<source>.FeedbackFree` to it instead.
2. With a microphone open in front of the loudspeaker, raise its gain slowly until it starts to ring: HOWL lights, a
   NOTCHES lamp lights and the screen shows the frequency; the ring stops. Raise it further: a second, a third.
3. Play music with a long held note: no lamp lights.
4. Push SETUP (it stays lit) and ring the room: the STATIC lamps (the last row) light; they stay after a restart.
5. CLEAR: the dynamic lamps go out; with SETUP lit, the static ones too. IN out: straight through.
