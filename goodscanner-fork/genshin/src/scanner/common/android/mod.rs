#[cfg(target_os = "android")]
pub mod android_game_controller;

#[cfg(target_os = "android")]
pub use android_game_controller::AndroidGenshinGameController;