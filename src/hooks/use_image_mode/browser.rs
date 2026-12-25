use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::js_sys::futures::{JsFuture, spawn_local};
use web_sys::js_sys::{Object, Promise, Reflect, Uint8ClampedArray};
use web_sys::{Window, window};

use super::sampling::{SAMPLE_BYTES, SAMPLE_SIZE, rounded_crop, sample_mode};
use super::{ImageMode, SampleRequest, UseImageModeOptions};

// Keep the native image APIs local to this hook without changing web-sys features.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Window, js_name = Window)]
    type SamplingWindow;

    #[wasm_bindgen(method, structural, catch, js_name = fetch)]
    fn fetch(
        this: &SamplingWindow,
        src: &str,
        options: &Object,
    ) -> Result<Promise<Response>, JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = createImageBitmap)]
    fn create_image_bitmap(
        this: &SamplingWindow,
        blob: &Blob,
    ) -> Result<Promise<ImageBitmap>, JsValue>;

    type AbortController;

    #[wasm_bindgen(constructor, catch)]
    fn new() -> Result<AbortController, JsValue>;

    #[wasm_bindgen(method, getter, structural, catch)]
    fn signal(this: &AbortController) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(method, structural, catch)]
    fn abort(this: &AbortController) -> Result<(), JsValue>;

    type Response;

    #[wasm_bindgen(method, getter, structural, catch)]
    fn ok(this: &Response) -> Result<bool, JsValue>;

    #[wasm_bindgen(method, structural, catch)]
    fn blob(this: &Response) -> Result<Promise<Blob>, JsValue>;

    type Blob;
    type ImageBitmap;

    #[wasm_bindgen(method, getter, structural, catch)]
    fn width(this: &ImageBitmap) -> Result<u32, JsValue>;

    #[wasm_bindgen(method, getter, structural, catch)]
    fn height(this: &ImageBitmap) -> Result<u32, JsValue>;

    #[wasm_bindgen(method, structural, catch)]
    fn close(this: &ImageBitmap) -> Result<(), JsValue>;

    type OffscreenCanvas;

    #[wasm_bindgen(constructor, catch)]
    fn new(width: u32, height: u32) -> Result<OffscreenCanvas, JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = getContext)]
    fn get_context(this: &OffscreenCanvas, kind: &str) -> Result<Option<CanvasContext>, JsValue>;

    #[wasm_bindgen(js_name = OffscreenCanvasRenderingContext2D)]
    type CanvasContext;

    #[wasm_bindgen(method, structural, catch, js_name = drawImage)]
    fn draw_image(
        this: &CanvasContext,
        image: &ImageBitmap,
        sx: f64,
        sy: f64,
        sw: f64,
        sh: f64,
        dx: f64,
        dy: f64,
        dw: f64,
        dh: f64,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = getImageData)]
    fn get_image_data(
        this: &CanvasContext,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    ) -> Result<ImageData, JsValue>;

    type ImageData;

    #[wasm_bindgen(method, getter, structural, catch)]
    fn data(this: &ImageData) -> Result<Uint8ClampedArray, JsValue>;
}

pub(super) fn use_browser_image_mode(
    src: Option<&str>,
    options: UseImageModeOptions,
) -> Option<ImageMode> {
    let request = SampleRequest::new(src, options);
    let mut result = use_signal(|| None::<(SampleRequest, ImageMode)>);
    let active = use_hook(|| Rc::new(RefCell::new(None::<Analysis>)));
    let cleanup = Rc::clone(&active);
    use_drop(move || stop_active(&cleanup));

    use_effect(use_reactive(&request, move |request| {
        stop_active(&active);
        if result.peek().is_some() {
            result.set(None);
        }
        if let Some(request) = request {
            let analysis = Analysis::start(request, result);
            *active.borrow_mut() = analysis;
        }
    }));

    // Source, region, and threshold gate the result even before the effect runs.
    result
        .read()
        .as_ref()
        .filter(|(sampled, _)| request.as_ref() == Some(sampled))
        .map(|(_, mode)| *mode)
        .or(options.fallback)
}

fn stop_active(active: &RefCell<Option<Analysis>>) {
    let analysis = active.borrow_mut().take();
    drop(analysis);
}

struct Analysis(Rc<PendingAnalysis>);

impl Analysis {
    fn start(
        request: SampleRequest,
        mut result: Signal<Option<(SampleRequest, ImageMode)>>,
    ) -> Option<Self> {
        let window = window()?.unchecked_into::<SamplingWindow>();
        let controller = AbortController::new().ok()?;
        let signal = controller.signal().ok()?;
        let analysis = Self(Rc::new(PendingAnalysis(RefCell::new(Some(controller)))));
        let options = Object::new();
        Reflect::set(&options, &"mode".into(), &"cors".into()).ok()?;
        Reflect::set(&options, &"signal".into(), &signal).ok()?;
        let response = window.fetch(&request.src, &options).ok()?;

        // Do not tie the decode future to the Dioxus scope. Even if a canceled
        // fetch or decode settles late, its bitmap must still be explicitly closed.
        let pending = Rc::downgrade(&analysis.0);
        spawn_local(async move {
            let bitmap = decode(&window, response).await;
            let Some(pending) = pending.upgrade() else {
                return;
            };
            let mode = bitmap.and_then(|bitmap| bitmap.sample(&request));
            if pending.is_pending() {
                if let Some(mode) = mode {
                    result.set(Some((request, mode)));
                }
                pending.stop();
            }
        });
        Some(analysis)
    }
}

impl Drop for Analysis {
    fn drop(&mut self) {
        self.0.stop();
    }
}

struct PendingAnalysis(RefCell<Option<AbortController>>);

impl PendingAnalysis {
    fn is_pending(&self) -> bool {
        self.0.borrow().is_some()
    }

    fn stop(&self) {
        let controller = self.0.borrow_mut().take();
        if let Some(controller) = controller {
            let _ = controller.abort();
        }
    }
}

async fn decode(window: &SamplingWindow, response: Promise<Response>) -> Option<Bitmap> {
    let response = JsFuture::from(response).await.ok()?;
    if !response.ok().ok()? {
        return None;
    }
    let blob = JsFuture::from(response.blob().ok()?).await.ok()?;
    JsFuture::from(window.create_image_bitmap(&blob).ok()?)
        .await
        .ok()
        .map(Bitmap)
}

struct Bitmap(ImageBitmap);

impl Bitmap {
    fn sample(&self, request: &SampleRequest) -> Option<ImageMode> {
        let width = self.0.width().ok()?;
        let height = self.0.height().ok()?;
        let [sx, sy, sw, sh] = rounded_crop(request.region, width, height)?;
        let size = f64::from(SAMPLE_SIZE);
        let canvas = OffscreenCanvas::new(SAMPLE_SIZE, SAMPLE_SIZE).ok()?;
        let context = canvas.get_context("2d").ok()??;
        context
            .draw_image(&self.0, sx, sy, sw, sh, 0.0, 0.0, size, size)
            .ok()?;
        let rgba = context
            .get_image_data(0.0, 0.0, size, size)
            .ok()?
            .data()
            .ok()?;
        let mut pixels = [0; SAMPLE_BYTES];
        if rgba.length() as usize != pixels.len() {
            return None;
        }
        rgba.copy_to(&mut pixels);
        Some(sample_mode(&pixels, request.threshold))
    }
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        let _ = self.0.close();
    }
}
