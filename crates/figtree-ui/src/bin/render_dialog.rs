//! Render one extracted dialog template to a PNG, headlessly.
//!
//!   cargo run -p figtree-ui --features renderer --bin render-dialog -- \
//!     --spec spec/dialogs.json --id sppeachw.dll:138 --out out/gj.png \
//!     [--scale 1.0] [--inventory out/gj.controls.json]
use figtree_ui::{dlu_x, dlu_y, render_dialog_traced, Dialog};
use std::{path::PathBuf, sync::Arc};

fn main() -> anyhow::Result<()> {
    let mut spec = "spec/dialogs.json".to_string();
    let mut all = false;
    let mut id = "sppeachw.dll:138".to_string();
    let mut out = PathBuf::from("out/dialog.png");
    let mut scale = 1.0f32;
    let mut inventory: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--spec" => spec = args.next().expect("--spec value"),
            "--id" => id = args.next().expect("--id value"),
            "--out" => out = PathBuf::from(args.next().expect("--out value")),
            "--scale" => scale = args.next().expect("--scale value").parse()?,
            "--inventory" => {
                inventory = Some(PathBuf::from(args.next().expect("--inventory value")))
            }
            "--all" => all = true,
            other => anyhow::bail!("unknown argument {other}"),
        }
    }
    if all {
        return render_all(&spec, &out, scale);
    }
    let dlg = Dialog::from_spec(&spec, &id)?;
    let size = egui::vec2(dlu_x(dlg.cx, scale), dlu_y(dlg.cy, scale));
    let drawn = Arc::new(std::sync::Mutex::new(figtree_ui::Drawn::new()));
    let sink = drawn.clone();
    let d = dlg.clone();
    let mut harness = egui_kittest::Harness::builder()
        .with_size(size)
        .build_ui(move |ui| render_dialog_traced(ui, &d, scale, &mut sink.lock().unwrap()));
    figtree_ui::theme::apply_scaled(&harness.ctx, scale);
    harness.run();
    let img = harness.render().map_err(|e| anyhow::anyhow!(e))?;
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir)?;
    }
    img.save(&out)?;
    let count = drawn.lock().unwrap().len();
    if let Some(path) = inventory {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&path, serde_json::to_vec_pretty(&*drawn.lock().unwrap())?)?;
    }
    println!(
        "wrote {} ({}x{}, {count} controls drawn)",
        out.display(),
        img.width(),
        img.height()
    );
    Ok(())
}

/// Render every template, so a broken parse shows up as a failed render.
fn render_all(spec: &str, dir: &std::path::Path, scale: f32) -> anyhow::Result<()> {
    let raw = std::fs::read_to_string(spec)?;
    let all: std::collections::BTreeMap<String, Dialog> = serde_json::from_str(&raw)?;
    std::fs::create_dir_all(dir)?;
    let mut failed = 0;
    for (id, dlg) in &all {
        if dlg.cx <= 0 || dlg.cy <= 0 || dlg.cx > 1400 || dlg.cy > 1000 {
            // Menus and toplevel frames are drawn by the shell, not here.
            continue;
        }
        let size = egui::vec2(dlu_x(dlg.cx, scale), dlu_y(dlg.cy, scale));
        let d = dlg.clone();
        let ok = std::panic::catch_unwind(|| {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(size)
                .build_ui(move |ui| figtree_ui::render_dialog(ui, &d, scale));
            figtree_ui::theme::apply_scaled(&harness.ctx, scale);
            harness.run();
            harness.render().map(|img| {
                let name = id.replace([':', '.', '/', '\\'], "_");
                let _ = img.save(dir.join(format!("{name}.png")));
            })
        });
        if ok.is_err() {
            failed += 1;
            eprintln!("render failed: {id}");
        }
    }
    println!("rendered {} templates, {failed} failed", all.len());
    Ok(())
}
