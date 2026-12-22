//! Asynchronous background image thumbnail decoder with bounded memory cache for side-by-side previews.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use image::{ImageReader, Limits};

const MAX_CACHE: usize = 64;
const THUMB_MAX: u32 = 360;
const IMAGE_EXTS: [&str; 9] = ["jpg", "jpeg", "png", "gif", "bmp", "webp", "tif", "tiff", "ico"];

pub fn is_previewable_image(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| IMAGE_EXTS.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

enum DecodeResult {
    Ready {
        path: String,
        size: [usize; 2],
        rgba: Vec<u8>,
    },
    Failed {
        path: String,
    },
}

pub enum ThumbState {
    Loading,
    Failed,
    Ready(TextureHandle),
}

pub struct ThumbCache {
    entries: HashMap<String, Option<TextureHandle>>,
    order: VecDeque<String>,
    pending: HashSet<String>,
    tx: Sender<DecodeResult>,
    rx: Receiver<DecodeResult>,
}

impl Default for ThumbCache {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            entries: HashMap::new(),
            order: VecDeque::new(),
            pending: HashSet::new(),
            tx,
            rx,
        }
    }
}

impl ThumbCache {
    pub fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(res) = self.rx.try_recv() {
            match res {
                DecodeResult::Ready { path, size, rgba } => {
                    self.pending.remove(&path);
                    let img = ColorImage::from_rgba_unmultiplied(size, &rgba);
                    let tex = ctx.load_texture(format!("thumb:{path}"), img, TextureOptions::LINEAR);
                    self.insert(path, Some(tex));
                    ctx.request_repaint();
                }
                DecodeResult::Failed { path } => {
                    self.pending.remove(&path);
                    self.insert(path, None);
                }
            }
        }
    }

    pub fn get(&mut self, ctx: &egui::Context, path: &str) -> ThumbState {
        if let Some(opt) = self.entries.get(path) {
            return match opt {
                Some(tex) => ThumbState::Ready(tex.clone()),
                None => ThumbState::Failed,
            };
        }
        if !is_previewable_image(path) {
            return ThumbState::Failed;
        }
        if self.pending.insert(path.to_owned()) {
            let tx = self.tx.clone();
            let path_owned = path.to_owned();
            let egui_ctx = ctx.clone();
            thread::spawn(move || {
                let res = decode_thumb(&path_owned).map_or_else(
                    || DecodeResult::Failed {
                        path: path_owned.clone(),
                    },
                    |(size, rgba)| DecodeResult::Ready {
                        path: path_owned.clone(),
                        size,
                        rgba,
                    },
                );
                let _ = tx.send(res);
                egui_ctx.request_repaint();
            });
        }
        ThumbState::Loading
    }

    fn insert(&mut self, path: String, value: Option<TextureHandle>) {
        if !self.entries.contains_key(&path) {
            self.order.push_back(path.clone());
        }
        self.entries.insert(path, value);
        while self.order.len() > MAX_CACHE {
            if let Some(old) = self.order.pop_front() {
                self.entries.remove(&old);
            }
        }
    }
}

fn decode_thumb(path: &str) -> Option<([usize; 2], Vec<u8>)> {
    let mut reader = ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(20_000);
    limits.max_image_height = Some(20_000);
    limits.max_alloc = Some(256 << 20);
    reader.limits(limits);
    let img = reader.decode().ok()?;
    let thumb = img.thumbnail(THUMB_MAX, THUMB_MAX).to_rgba8();
    let size = [thumb.width() as usize, thumb.height() as usize];
    Some((size, thumb.into_raw()))
}
