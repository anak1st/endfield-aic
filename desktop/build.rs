fn main() {
    // 图标目录参与可执行文件资源嵌入：声明依赖后，目录内任何改动都会重新触发构建脚本。
    println!("cargo::rerun-if-changed=icons");
    tauri_build::build();
}
