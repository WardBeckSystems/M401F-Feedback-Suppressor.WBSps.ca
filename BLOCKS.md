# Block diagrams: Feedback-Suppressor.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M401F Feedback Suppressor

Read from: [rust/src/lib.rs](rust/src/lib.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| INPUT | input | Planar audio of the flow, processed in place | – |
| CHAIN ON | switch | Insert off in the chain: the whole insert is bypassed, pre and post stage included | `racks/m401f/on` |
| PRE GAIN | gain | Host pre stage (Ward-Beck-Plugin-Core): -20 to +40 dB | `racks/m401f/pre_gain_db` |
| DRIVE IN | dynamics | Soft clip tanh(k x) / tanh(k), k = drive % / 10; none at 0 % | `racks/m401f/pre_drive` |
| IN | switch | IN out: straight through, detector stops | `racks/m401f/insert` |
| 12 NOTCHES | filter | Peaking biquads in series on every channel: 8 dynamic, 4 static; WIDTH 1/10 to 1/80 octave | `racks/m401f/width` |
| MONO SUM | mixer | Average of the channels after the notches, into a 4096 sample ring | – |
| FFT | processor | 4096 point Hann window every 2048 samples | – |
| PEAK PICKER | detector | Peaks from 60 Hz to 0.45 x rate, over -70 dBFS and SENS (6 to 24 dB) above the neighbour bins; 8 strongest | `racks/m401f/sens_db` |
| GROWTH TRACKER | detector | Follows peaks within 1.5 bins; 3 rises in a row of 0.5 dB or more = howl | – |
| NOTCH ALLOCATOR | control | New notch at DEPTH (6 to 18 dB), a repeat deepens by 3 dB to 18; SETUP fills static notches first | `racks/m401f/depth_db` `racks/m401f/setup` |
| RELEASE / CLEAR | control | Dynamic notch removed after 30 s with no howl; CLEAR removes dynamic notches (all in SETUP) | `racks/m401f/clear` |
| HOWL DISPLAY | meter | HOWL lamp for 1 s, last frequency, lamps N1 to N12 | – |
| DRIVE OUT | dynamics | The same soft clip after the module | `racks/m401f/out_drive` |
| OUTPUT TRIM | gain | Host post stage: -20 to +20 dB | `racks/m401f/out_db` |
| OUTPUT | output | The flow after the insert | – |
