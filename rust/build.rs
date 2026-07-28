// BoltFFI 0.28 不再需要 build.rs 进行元数据收集。
// CLI 工具 boltffi build 和 boltffi generate 直接扫描源码，
// 无需 build.rs 辅助。
// 保留空 build.rs 以保持与 0.27 之前的兼容性。
fn main() {
    // 空操作 — BoltFFI 0.28 的元数据由 CLI 直接收集
}