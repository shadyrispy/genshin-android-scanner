use anyhow::{Context, Result};
use image::RgbImage;

use yas::ocr::ImageToText;

/// Create an OCR model for the specified backend.
///
/// Supported backends:
/// - `"ppocrv6"` / `"paddlev6"`: PaddleOCR v6 tiny (4.4M, best for Android)
/// - `"ppocrv4"` / `"paddlev4"`: PaddleOCR v4 (11M, best for substats)
/// - `"ppocrv5"` / `"paddlev5"`: PaddleOCR v5 (16M, best for names/text)
/// - default on Android: v6; default on desktop: v4
///
/// All model weights are embedded at compile time via `include_bytes!`.
pub fn create_ocr_model(backend: &str) -> Result<Box<dyn ImageToText<RgbImage> + Send>> {
    match backend.to_lowercase().as_str() {
        "paddlev6" | "ppocrv6" => {
            let model_bytes = include_bytes!("models/PP-OCRv6_tiny_rec.onnx");
            let dict_str = include_str!("models/ppocrv6_dict.txt");
            let mut dict_vec: Vec<String> =
                dict_str.lines().map(|l| l.trim().to_string()).collect();
            dict_vec.push(String::from(" "));
            let model = yas::ocr::PPOCRModel::new(model_bytes, dict_vec)
                .context("ONNX v6模型初始化失败\
                         / ONNX v6 model init failed")?;
            Ok(Box::new(model))
        },
        "paddlev5" | "ppocrv5" => {
            let model_bytes = include_bytes!("models/PP-OCRv5_mobile_rec.onnx");
            let dict_str = include_str!("models/ppocrv5_dict.txt");
            let mut dict_vec: Vec<String> =
                dict_str.lines().map(|l| l.trim().to_string()).collect();
            dict_vec.push(String::from(" "));
            let model = yas::ocr::PPOCRModel::new(model_bytes, dict_vec)
                .context("ONNX v5模型初始化失败\
                         / ONNX v5 model init failed")?;
            Ok(Box::new(model))
        },
        "paddlev4" | "ppocrv4" => {
            let model_bytes = include_bytes!("models/ch_PP-OCRv4_rec_infer.onnx");
            let dict_str = include_str!("models/ppocr_keys_v1.txt");
            let mut dict_vec: Vec<String> =
                dict_str.lines().map(|l| l.trim().to_string()).collect();
            dict_vec.push(String::from(" "));
            let model = yas::ocr::PPOCRModel::new(model_bytes, dict_vec)
                .context("ONNX v4模型初始化失败\
                         / ONNX v4 model init failed")?;
            Ok(Box::new(model))
        },
        _ => {
            // Default: v6 on Android, v4 on other platforms
            #[cfg(target_os = "android")]
            {
                let model_bytes = include_bytes!("models/PP-OCRv6_tiny_rec.onnx");
                let dict_str = include_str!("models/ppocrv6_dict.txt");
                let mut dict_vec: Vec<String> =
                    dict_str.lines().map(|l| l.trim().to_string()).collect();
                dict_vec.push(String::from(" "));
                let model = yas::ocr::PPOCRModel::new(model_bytes, dict_vec)
                    .context("ONNX v6模型初始化失败\
                             / ONNX v6 model init failed")?;
                Ok(Box::new(model))
            }
            #[cfg(not(target_os = "android"))]
            {
                let model_bytes = include_bytes!("models/ch_PP-OCRv4_rec_infer.onnx");
                let dict_str = include_str!("models/ppocr_keys_v1.txt");
                let mut dict_vec: Vec<String> =
                    dict_str.lines().map(|l| l.trim().to_string()).collect();
                dict_vec.push(String::from(" "));
                let model = yas::ocr::PPOCRModel::new(model_bytes, dict_vec)
                    .context("ONNX v4模型初始化失败\
                             / ONNX v4 model init failed")?;
                Ok(Box::new(model))
            }
        },
    }
}
