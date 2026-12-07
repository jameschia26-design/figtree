//! Side-by-side layout checks: screenshot overlay diff and control inventory diff.
//!
//! Headless geometry checks for the parity matrix. Vendor captures are never
//! committed; they are read from a local path given on the command line.
use anyhow::{Context, Result};
use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, process::ExitCode};

/// Where our render sits inside a VM capture.
#[derive(Serialize, Deserialize, Debug, Clone)]
struct Align {
    scale: f32,
    x: i32,
    y: i32,
    iw: u32,
    ih: u32,
    mae: f32,
}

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
    let cmd = args.next().unwrap_or_else(usage);
    let rest: Vec<String> = args.collect();
    match cmd.as_str() {
        "diff" => {
            let a = flag(&rest, "--figtree").context("--figtree <png>")?;
            let b = flag(&rest, "--vm").context("--vm <png>")?;
            let out = flag(&rest, "--out").map(PathBuf::from);
            let align: Option<Align> = match flag(&rest, "--align") {
                Some(p) => Some(serde_json::from_str(&std::fs::read_to_string(p)?)?),
                None => None,
            };
            let crop = match flag(&rest, "--crop") {
                Some(c) => {
                    let p: Vec<u32> = c.split(',').filter_map(|n| n.trim().parse().ok()).collect();
                    anyhow::ensure!(p.len() == 4, "--crop needs x,y,w,h");
                    Some((p[0], p[1], p[2], p[3]))
                }
                None => None,
            };
            let (ratio, size) = overlay(&a, &b, out.as_deref(), align.as_ref(), crop)?;
            println!("mismatch {:.2}% over {}x{}", ratio * 100.0, size.0, size.1);
            // The overlay is evidence, not the layout gate: the reference draws
            // with its own fonts, so pixels never match exactly. Pass --gate to
            // fail on a percentage instead, and see PLAN.md section 5.
            match flag(&rest, "--gate").and_then(|v| v.parse::<f32>().ok()) {
                Some(limit) => Ok(if ratio <= limit {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }),
                None => Ok(ExitCode::SUCCESS),
            }
        }
        "align" => {
            let a = flag(&rest, "--figtree").context("--figtree <png>")?;
            let b = flag(&rest, "--vm").context("--vm <png>")?;
            let params = align(&a, &b)?;
            println!(
                "best scale {:.3} at ({}, {}), mean abs diff {:.1}",
                params.scale, params.x, params.y, params.mae
            );
            if let Some(p) = flag(&rest, "--out") {
                std::fs::write(p, serde_json::to_vec_pretty(&params)?)?;
            }
            Ok(ExitCode::SUCCESS)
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
    "usage: figtree-parity diff --figtree a.png --vm b.png [--align align.json | --crop x,y,w,h] [--out diff.png] |
     figtree-parity align --figtree a.png --vm b.png [--out align.json] |
     figtree-parity controls --spec spec/dialogs.json --id sppeachw.dll:138 --inventory drawn.json"
        .to_string()
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn overlay(
    a_path: &str,
    b_path: &str,
    out: Option<&std::path::Path>,
    align: Option<&Align>,
    crop: Option<(u32, u32, u32, u32)>,
) -> Result<(f32, (u32, u32))> {
    let a = image::open(a_path)?.to_rgba8();
    let full = image::open(b_path)?.to_rgba8();
    let (w, h) = a.dimensions();
    let b0 = if let Some(al) = align {
        let cw = (al.iw as f32 * al.scale).round() as u32;
        let ch = (al.ih as f32 * al.scale).round() as u32;
        anyhow::ensure!(
            al.x >= 0
                && al.y >= 0
                && al.x as u32 + cw <= full.width()
                && al.y as u32 + ch <= full.height(),
            "alignment window outside the capture"
        );
        // The coarse align pass lands within a few pixels; a one-pixel local
        // search on the mismatch count fixes that without changing scale.
        let mut best = (u64::MAX, al.x, al.y);
        for dy in -20i32..=20 {
            for dx in -20i32..=20 {
                let x = al.x + dx;
                let y = al.y + dy;
                if x < 0 || y < 0 || x as u32 + cw > full.width() || y as u32 + ch > full.height() {
                    continue;
                }
                let n = shift_mismatch(&a, &full, x as u32, y as u32, cw, ch);
                if n < best.0 {
                    best = (n, x, y);
                }
            }
        }
        let (_, x, y) = best;
        if (x, y) != (al.x, al.y) {
            println!("refined offset ({x}, {y}) from ({}, {})", al.x, al.y);
        }
        image::imageops::resize(
            &image::imageops::crop_imm(&full, x as u32, y as u32, cw, ch).to_image(),
            w,
            h,
            image::imageops::FilterType::Triangle,
        )
    } else {
        match crop {
            Some((x, y, cw, ch)) => {
                anyhow::ensure!(
                    x + cw <= full.width() && y + ch <= full.height(),
                    "--crop window outside the capture"
                );
                image::imageops::crop_imm(&full, x, y, cw, ch).to_image()
            }
            None => full,
        }
    };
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

/// Find the scale and offset that map our render onto the VM capture.
///
/// The window origin and the dialog-unit-to-pixel factor are both unknown, so
/// this searches them together on a subsampled grayscale image, then refines.
/// Differing pixels between a render and a window of the capture, at the same
/// scale, used to fine-tune the alignment offset.
fn shift_mismatch(a: &RgbaImage, full: &RgbaImage, x: u32, y: u32, cw: u32, ch: u32) -> u64 {
    let (w, h) = a.dimensions();
    let mut miss = 0u64;
    for yy in 0..h {
        let sy = y + (yy as f32 * ch as f32 / h as f32) as u32;
        if sy >= full.height() {
            continue;
        }
        for xx in 0..w {
            let sx = x + (xx as f32 * cw as f32 / w as f32) as u32;
            if sx >= full.width() {
                continue;
            }
            let pa = a.get_pixel(xx, yy);
            let pb = full.get_pixel(sx, sy);
            let d = (pa[0] as i32 - pb[0] as i32).abs()
                + (pa[1] as i32 - pb[1] as i32).abs()
                + (pa[2] as i32 - pb[2] as i32).abs();
            if d > 60 {
                miss += 1;
            }
        }
    }
    miss
}

fn align(a_path: &str, b_path: &str) -> Result<Align> {
    let a = image::open(a_path)?.to_luma8();
    let b = image::open(b_path)?.to_luma8();
    let (aw, ah) = a.dimensions();
    anyhow::ensure!(aw > 0 && ah > 0, "empty render");
    let bw = b.width() as i32;
    let bh = b.height() as i32;
    let mut best: Option<Align> = None;
    let mut scale = 0.6f32;
    while scale <= 1.81 {
        let sw = (aw as f32 * scale) as i32;
        let sh = (ah as f32 * scale) as i32;
        if sw < 100 || sh < 60 || sw > bw || sh > bh {
            scale += 0.05;
            continue;
        }
        let mut y = 0;
        while y <= bh - sh {
            let mut x = 0;
            while x <= bw - sw {
                let mae = window_mae(&a, &b, scale, x, y);
                if best.as_ref().is_none_or(|b| mae < b.mae) {
                    best = Some(Align {
                        scale,
                        x,
                        y,
                        iw: aw,
                        ih: ah,
                        mae,
                    });
                }
                x += 8;
            }
            y += 8;
        }
        scale += 0.05;
    }
    let base = best.context("no scale fits the capture")?;
    let mut best = base.clone();
    for ds in [-0.02f32, 0.0, 0.02] {
        for dy in -6..=6 {
            for dx in -6..=6 {
                let s = (base.scale + ds).max(0.3);
                let x = base.x + dx;
                let y = base.y + dy;
                let sw = (aw as f32 * s) as i32;
                let sh = (ah as f32 * s) as i32;
                if x < 0 || y < 0 || x + sw > bw || y + sh > bh {
                    continue;
                }
                let mae = window_mae(&a, &b, s, x, y);
                if mae < best.mae {
                    best = Align {
                        scale: s,
                        x,
                        y,
                        iw: aw,
                        ih: ah,
                        mae,
                    };
                }
            }
        }
    }
    Ok(best)
}

fn window_mae(a: &image::GrayImage, b: &image::GrayImage, scale: f32, ox: i32, oy: i32) -> f32 {
    let (aw, ah) = a.dimensions();
    let mut sum = 0u64;
    let mut n = 0u64;
    let mut y = 0u32;
    while y < ah {
        let mut x = 0u32;
        while x < aw {
            let pa = a.get_pixel(x, y)[0] as i32;
            let bx = ox + (x as f32 * scale) as i32;
            let by = oy + (y as f32 * scale) as i32;
            if bx >= 0 && by >= 0 && (bx as u32) < b.width() && (by as u32) < b.height() {
                let pb = b.get_pixel(bx as u32, by as u32)[0] as i32;
                sum += (pa - pb).unsigned_abs() as u64;
                n += 1;
            }
            x += 4;
        }
        y += 4;
    }
    if n == 0 {
        f32::MAX
    } else {
        sum as f32 / n as f32
    }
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
    println!(
        "{} template controls, {} not drawn as specified",
        want.len(),
        missing
    );
    Ok(if missing == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
