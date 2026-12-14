//! ColorFlows in ProCraft. The whole interface is the web page in assets/index.html; this side
//! opens it, hands it the paint colour, what it keeps and the pictures it asks for, and paints
//! with what it picks.

use procraft_plugin::serde_json::{Value, json};
use procraft_plugin::{Message, Plugin, Result, app, base64, brush, commands, document, events, files, layers, pixels, storage, ui};

const PANEL: &str = "colorflows";
/// A web post carries at most 256 KB: pictures go in parts of this much base64.
const PART: usize = 200_000;
/// The layer comes to the page at most this long on its long side: plenty to pick colours from.
const LAYER_SIDE: u32 = 800;

#[derive(Default)]
struct ColorFlows;

fn post(data: Value) {
    let _ = ui::web_post(PANEL, &data);
}

fn error(text: &str) {
    post(json!({ "pickError": text }));
}

/// `bytes` to the page as base64 in parts, under `kind`, with `extra` beside each part.
fn send(kind: &str, bytes: &[u8], extra: Value) {
    let text = base64::encode(bytes);
    let n = text.len().div_ceil(PART).max(1);
    for i in 0..n {
        let mut part = json!({ "i": i, "n": n, "data": &text[i * PART..((i + 1) * PART).min(text.len())] });
        if let (Some(p), Some(e)) = (part.as_object_mut(), extra.as_object()) {
            p.extend(e.clone());
        }
        post(json!({ kind: part }));
    }
}

/// The current layer, a point every few pixels (straight RGBA, not premultiplied), to the page.
fn send_layer() -> Result<()> {
    let info = document::info()?;
    let Some(layer) = layers::current()? else { return Ok(error("Aucun calque")) };
    let (w, h) = (info.width.max(1), info.height.max(1));
    let k = (LAYER_SIDE as f32 / w.max(h) as f32).min(1.0);
    let (ow, oh) = (((w as f32 * k).round() as u32).max(1), ((h as f32 * k).round() as u32).max(1));
    let mut out = vec![0_u8; (ow * oh * 4) as usize];
    // ponytail: point sampling, one row read per output row; an average over each cell if picks look noisy
    for oy in 0..oh {
        let y = (oy as u64 * h as u64 / oh as u64) as i32;
        let row = pixels::read(layer.id, 0, y, w, 1)?;
        for ox in 0..ow {
            let x = (ox as u64 * w as u64 / ow as u64) as usize * 4;
            let a = row[x + 3] as u32;
            let o = ((oy * ow + ox) * 4) as usize;
            if a > 0 {
                for c in 0..3 {
                    out[o + c] = (row[x + c] as u32 * 255 / a).min(255) as u8;
                }
            }
            out[o + 3] = a as u8;
        }
    }
    send("raw", &out, json!({ "w": ow, "h": oh }));
    Ok(())
}

impl Plugin for ColorFlows {
    fn start(&mut self) -> Result<()> {
        commands::register("open", "ColorFlows")?;
        ui::menu_item("open-canvas", "ColorFlows", "open", ui::Place::Canvas)?;
        ui::menu_item("open-card", "Ouvrir ColorFlows", "open", ui::Place::Card)?;
        ui::menu_item("open-pen", "ColorFlows", "open", ui::Place::Pen)?;
        events::subscribe(&[events::COLOUR_CHANGE])
    }

    fn command(&mut self, name: &str, _args: Value) {
        if name == "open" {
            let _ = ui::WebPanel::new(PANEL, "index.html", 400.0, 740.0).title("ColorFlows").show();
            let state = storage::get("state").ok().flatten().unwrap_or(Value::Null);
            let platform = app::info().map(|i| i.platform).unwrap_or_default();
            post(json!({ "platform": platform, "state": state, "colour": brush::colour().ok() }));
        }
    }

    fn event(&mut self, event: &str, fields: Value) {
        if event == events::COLOUR_CHANGE {
            post(json!({ "colour": fields["rgb"] }));
        }
    }

    /// `{ paint: 0xRRGGBB }` paints with it, `{ state }` is kept for the next time,
    /// `{ pick: true }` asks for a picture, `{ layer: true }` for the current layer.
    fn web(&mut self, _panel: &str, data: Value) {
        if let Some(rgb) = data["paint"].as_u64() {
            let _ = brush::set_colour(rgb as u32);
        }
        if let Some(state) = data.get("state") {
            let _ = storage::set("state", state.clone());
        }
        if data["pick"] == true && files::pick(&["image/*"]).is_err() {
            error("Le choix d'une image n'est pas possible ici");
        }
        if data["layer"] == true && send_layer().is_err() {
            error("Ce calque ne se lit pas (un calque de pixels, ouvert, est nécessaire)");
        }
    }

    fn other(&mut self, message: Message) {
        // the picture picked, read, handed to the page and let go
        if let Message::Picked { files: picked, .. } = message
            && let Some(f) = picked.first()
        {
            match files::read(&f.path) {
                Ok(bytes) => send("file", &bytes, json!({})),
                Err(_) => error("Image illisible"),
            }
            let _ = files::delete(&f.path);
        }
    }
}

procraft_plugin::export!(ColorFlows);
