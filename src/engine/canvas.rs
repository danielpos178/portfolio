use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, Window};

pub struct CanvasContext {
    pub canvas: HtmlCanvasElement,
    pub ctx: CanvasRenderingContext2d,
    pub width: f64,
    pub height: f64,
    pub dpi: f64,
}

impl CanvasContext {
    pub fn new(canvas_id: &str) -> Result<Self, String> {
        let window = web_sys::window().ok_or("No global window object found")?;
        let document = window.document().ok_or("No document object found")?;
        let element = document
            .get_element_by_id(canvas_id)
            .ok_or_else(|| format!("Element with id '{}' not found", canvas_id))?;

        let canvas = element
            .dyn_into::<HtmlCanvasElement>()
            .map_err(|_| "Target element is not an HtmlCanvasElement")?;

        let ctx = canvas
            .get_context("2d")
            .map_err(|e| format!("Failed to get 2d context: {:?}", e))?
            .ok_or("2d context returned null")?
            .dyn_into::<CanvasRenderingContext2d>()
            .map_err(|_| "Failed to cast context to CanvasRenderingContext2d")?;

        let mut instance = Self {
            canvas,
            ctx,
            width: 0.0,
            height: 0.0,
            dpi: 1.0,
        };

        instance.resize(&window)?;
        Ok(instance)
    }

    pub fn resize(&mut self, window: &Window) -> Result<(), String> {
        let inner_width = window
            .inner_width()
            .map_err(|e| format!("{:?}", e))?
            .as_f64()
            .unwrap_or(800.0);

        let inner_height = window
            .inner_height()
            .map_err(|e| format!("{:?}", e))?
            .as_f64()
            .unwrap_or(600.0);

        let dpi = window.device_pixel_ratio().max(1.0);

        self.width = inner_width;
        self.height = inner_height;
        self.dpi = dpi;

        self.canvas.set_width((inner_width * dpi) as u32);
        self.canvas.set_height((inner_height * dpi) as u32);

        // Reset transformation matrix and scale for HiDPI sharpness
        self.ctx
            .set_transform(dpi, 0.0, 0.0, dpi, 0.0, 0.0)
            .map_err(|e| format!("Failed to set context scale transform: {:?}", e))?;

        Ok(())
    }
}
