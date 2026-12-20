// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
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
