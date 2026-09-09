use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn grayscale(data: &mut [u8], width: u32, height: u32) {
    let pixel_count = (width * height) as usize;
    for i in 0..pixel_count {
        let r = data[i * 4] as f64;
        let g = data[i * 4 + 1] as f64;
        let b = data[i * 4 + 2] as f64;
        let gray = (0.299 * r + 0.587 * g + 0.114 * b) as u8;
        data[i * 4] = gray;
        data[i * 4 + 1] = gray;
        data[i * 4 + 2] = gray;
    }
}

#[wasm_bindgen]
pub fn crop(
    data: &[u8],
    src_width: u32,
    _src_height: u32,
    x: u32,
    y: u32,
    crop_width: u32,
    crop_height: u32,
) -> Vec<u8> {
    let mut result = Vec::with_capacity((crop_width * crop_height * 4) as usize);
    for row in 0..crop_height {
        let src_offset = ((y + row) * src_width + x) as usize * 4;
        let end = src_offset + crop_width as usize * 4;
        result.extend_from_slice(&data[src_offset..end]);
    }
    result
}

#[wasm_bindgen]
pub fn rotate_left(data: &[u8], width: u32, height: u32) -> Vec<u8> {
    let new_width = height;
    let new_height = width;
    let mut result = vec![0u8; (new_width * new_height * 4) as usize];
    
    for y in 0..height {
        for x in 0..width {
            let src_offset = (y * width + x) as usize * 4;
            let dst_offset = (x * new_width + (height - 1 - y)) as usize * 4;
            result[dst_offset..dst_offset + 4].copy_from_slice(&data[src_offset..src_offset + 4]);
        }
    }
    result
}

#[wasm_bindgen]
pub fn rotate_right(data: &[u8], width: u32, height: u32) -> Vec<u8> {
    let new_width = height;
    let new_height = width;
    let mut result = vec![0u8; (new_width * new_height * 4) as usize];
    
    for y in 0..height {
        for x in 0..width {
            let src_offset = (y * width + x) as usize * 4;
            let dst_offset = (x * new_width + (height - 1 - y)) as usize * 4;
            result[dst_offset..dst_offset + 4].copy_from_slice(&data[src_offset..src_offset + 4]);
        }
    }
    result
}

#[wasm_bindgen]
pub fn flip_horizontal(data: &mut [u8], width: u32, height: u32) {
    for y in 0..height {
        for x in 0..width / 2 {
            let left = (y * width + x) as usize * 4;
            let right = (y * width + (width - 1 - x)) as usize * 4;
            
            for i in 0..4 {
                let temp = data[left + i];
                data[left + i] = data[right + i];
                data[right + i] = temp;
            }
        }
    }
}

#[wasm_bindgen]
pub fn flip_vertical(data: &mut [u8], width: u32, height: u32) {
    for y in 0..height / 2 {
        for x in 0..width {
            let top = (y * width + x) as usize * 4;
            let bottom = ((height - 1 - y) * width + x) as usize * 4;
            
            for i in 0..4 {
                let temp = data[top + i];
                data[top + i] = data[bottom + i];
                data[bottom + i] = temp;
            }
        }
    }
}

pub fn get_image_data_from_canvas(canvas_id: &str) -> Result<Vec<u8>, JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("No window"))?;
    let document = window.document().ok_or_else(|| JsValue::from_str("No document"))?;
    let canvas = document
        .get_element_by_id(canvas_id)
        .ok_or_else(|| JsValue::from_str("Canvas not found"))?
        .dyn_into::<web_sys::HtmlCanvasElement>()?;
    let ctx = canvas
        .get_context("2d")?
        .ok_or_else(|| JsValue::from_str("No 2d context"))?
        .dyn_into::<web_sys::CanvasRenderingContext2d>()?;
    let image_data = ctx.get_image_data(0.0, 0.0, canvas.width() as f64, canvas.height() as f64)?;
    Ok(image_data.data().to_vec())
}

pub fn put_image_data_to_canvas(
    canvas_id: &str,
    data: &[u8],
    width: u32,
    height: u32,
) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("No window"))?;
    let document = window.document().ok_or_else(|| JsValue::from_str("No document"))?;
    let canvas = document
        .get_element_by_id(canvas_id)
        .ok_or_else(|| JsValue::from_str("Canvas not found"))?
        .dyn_into::<web_sys::HtmlCanvasElement>()?;
    let ctx = canvas
        .get_context("2d")?
        .ok_or_else(|| JsValue::from_str("No 2d context"))?
        .dyn_into::<web_sys::CanvasRenderingContext2d>()?;
    let image_data = web_sys::ImageData::new_with_u8_clamped_array_and_sh(
        wasm_bindgen::Clamped(data),
        width,
        height,
    )?;
    ctx.put_image_data(&image_data, 0.0, 0.0)?;
    Ok(())
}
