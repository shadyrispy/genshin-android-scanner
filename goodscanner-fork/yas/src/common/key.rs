// goodscanner-fork/yas/src/common/key.rs
//
// 跨平台按键枚举，用于 Android 控制器的按键操作。
// 与 BoltFFI 桥接的 PlatformKey 一一对应。
// 桌面端使用 enigo::Key，此枚举仅用于 Android 端。

/// 按键枚举，对应 Android 手机端的屏幕按钮映射。
pub enum Key {
    Escape,
    Character(char),
    Tab,
    Enter,
}