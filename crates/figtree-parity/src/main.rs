//! Side-by-side layout checks: screenshot overlay diff and control inventory diff.
//!
//! Escaped, headless geometry checks for the parity matrix. Vendor captures are
//! never committed; they are read from a local path given on the command line.
use anyhow::{Context, Result};
use image::{Rgba, RgbaImage};
use std::{path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<ExitCode> {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().unwrap_or_else(|| usage());
    let rest: Vec<String> = args.collect();
    match cmd.as_str() {
        "diff" => {
            let a = flag(&rest, "--figtree").context("--figtree <png>")?;
            let b = flag(&rest, "--vm").context("--vm <png>")?;
            let out = flag(&rest, "--out").map(PathBuf::from);
            let crop = flag(&rest, "--crop").and_then(|c| {
                let p: Vec<u32> = c.split(',').filter_map(|n| n.trim().parse().ok()).collect();
                (p.len() == 4).then(|| (p[0], p[1], p[2], p[3]))
            });
            let (ratio, size) = overlay(&a, &b, out.as_deref(), crop)?;
            println!("mismatch {:.2}% over {}x{}", ratio * 100.0, size.0, size.1);
            // Geometry parity gate: more than 12% differing pixels fails.
            Ok(if ratio <= 0.12 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        "controls" => {
            let spec = flag(&rest, "--spec").context("--spec <dialogs.json>")?;
            let id = flag(&rest, "--id").context("--id <dll:dialog>")?;
            let inv = flag(&rest, "--inventory").context("--inventory <json>")?;
            compare_controls(&spec, &id, &inv)
        }
        other => anyhow::bail!("unknown command {other}, {}", usage()),
    }
}

fn usage() -> String {
    "usage: figtree-parity diff --figtree a.png --vm b.png [--crop x,y,w,h] [--out diff.png] | \
     figtree-parity controls --spec spec/dialogs.json --id sppeachw.dll:138 --inventory drawn.json"
        .to_string()
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

/// Nearest-neighbour rescale of `b` onto `a`'s canvas, then classify pixels:
/// green where both agree within tolerance, red where they differ.
fn overlay(
    a_path: &str,
    b_path: &str,
    out: Option<&std::path::Path>,
    crop: Option<(u32, u32, u32, u32)>,
) -> Result<(f32, (u32, u32))> {
    let a = image::open(a_path)?.to_rgba8();
    let full = image::open(b_path)?.to_rgba8();
    let b0 = match crop {
        Some((x, y, w, h)) => image::imageops::crop_imm(&full, x, y, w, h).to_image(),
        None => full,
    };
    let (w, h) = a.dimensions();
    let b = if b0.dimensions() == (w, h) {
        b0
    } else {
        image::imageops::resize(&b0, w, h, image::imageops::FilterType::Nearest)
    };
    let mut diff = RgbaImage::new(w, h);
    let mut miss = 0u64;
    for y in 0..h {
        for x in 0..w {
            let pa = a.get_pixel(x, y);
            let pb = b.get_pixel(x, y);
            let d = (pa[0] as i32 - pb[0] as i32).abs()
                + (pa[1] as i32 - pb[1] as i32).abs()
                + (pa[2] as i32 - pb[2] as i32).abs();
            if d > 60 {
                miss += 1;
                diff.put_pixel(x, y, Rgba([220, 30, 30, 200]));
            } else {
                diff.put_pixel(x, y, Rgba([pa[0], pa[1], pa[2], 120]));
            }
        }
    }
    if let Some(p) = out {
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir)?;
        }
        diff.save(p)?;
    }
    let ratio = miss as f32 / (w as f32 * h as f32);
    Ok((ratio, (w, h)))
}

/// Compare what the renderer drew against the template's control list.
fn compare_controls(spec: &str, id: &str, inventory: &str) -> Result<ExitCode> {
    let spec_raw = std::fs::read_to_string(spec)?;
    let all: serde_json::Value = serde_json::from_str(&spec_raw)?;
    let dlg = all
        .get(id)
        .with_context(|| format!("dialog {id} not in {spec}"))?;
    let want: Vec<(u64, i64, i64, i64, i64)> = dlg["controls"]
        .as_array()
        .context("controls")?
        .iter()
        .map(|c| {
            (
                c["id"].as_u64().unwrap_or(0),
                c["x"].as_i64().unwrap_or(0),
                c["y"].as_i64().unwrap_or(0),
                c["w"].as_i64().unwrap_or(0),
                c["h"].as_i64().unwrap_or(0),
            )
        })
        .collect();
    let drawn_raw = std::fs::read_to_string(inventory)?;
    let drawn: Vec<(u64, f32, f32, f32, f32)> = serde_json::from_str(&drawn_raw)?;
    let mut missing = 0;
    for (cid, x, y, w, h) in &want {
        if *w <= 0 || *h <= 0 || *cid == 0 {
            continue;
        }
        let hit = drawn.iter().any(|(did, dx, dy, dw, dh)| {
            did == cid
                && (dx - *x as f32).abs() <= 2.0
                && (dy - *y as f32).abs() <= 2.0
                && (dw - *w as f32).abs() <= 2.0
                && (dh - *h as f32).abs() <= 2.0
        });
        if !hit {
            missing += 1;
            eprintln!("control {cid} ({x},{y},{w},{h}) not drawn at its unit rectangle");
        }
    }
    println!("{} template controls, {} not drawn as specified", want.len(), missing);
    Ok(if missing == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}
