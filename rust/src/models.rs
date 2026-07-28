use boltffi::*;

#[data]
#[derive(Clone, Debug)]
pub enum ScanType {
    Artifacts,
    Weapons,
    Characters,
}

#[data]
pub struct ScanConfig {
    pub scan_type: ScanType,
    pub language: String,
    pub model_dir: String,
}

#[data]
pub struct ScanResult {
    pub good_json: String,
    pub items_scanned: u32,
    pub items_skipped: u32,
    pub duration_ms: u64,
}

#[error]
pub enum ScanError {
    Generic { message: String },
    Permission { detail: String },
    Ocr { detail: String },
    Cancelled,
}

#[data]
#[derive(Clone, Copy)]
pub struct ScreenSize {
    pub width: u32,
    pub height: u32,
}

#[data]
#[derive(Clone)]
pub enum PlatformKey {
    Escape,
    CharacterB,
    CharacterC,
    CharacterV,
    Tab,
    Enter,
}