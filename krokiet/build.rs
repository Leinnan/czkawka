use image::GenericImageView;
use std::env;

fn main() {
    if env::var("SLINT_STYLE").is_err() || env::var("SLINT_STYLE") == Ok(String::new()) {
        slint_build::compile_with_config("ui/main_window.slint", slint_build::CompilerConfiguration::new().with_style("fluent-dark".into())).expect("Unable to compile slint file");
    } else {
        slint_build::compile("ui/main_window.slint").expect("Unable to compile slint file");
    }

    let target = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let input_path = "icons/krokiet_logo.png";
    let output_path = "icons/icon.ico";

    println!("cargo:rerun-if-changed={}", input_path);
    println!("cargo:rerun-if-changed=icon.rc");

    // --- Part 1: Convert PNG to ICO (Same as before) ---
    let img = image::open(input_path).expect("Failed to open PNG");
    let (width, height) = img.dimensions();
    let file = std::fs::File::create(output_path).expect("Failed to create .ico file");
    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
    let rgba = img.to_rgba8().into_raw();
    let icon_image = ico::IconImage::from_rgba_data(width, height, rgba);
    let icon_dir_entry = ico::IconDirEntry::encode(&icon_image).expect("Failed to encode image");
    icon_dir.add_entry(icon_dir_entry);
    icon_dir.write(file).expect("Failed to write ICO file");

    // --- Part 2: Embed the Resource ---
    // Only run this when targeting Windows
    if target == "windows" {
        embed_resource::compile("icon.rc", embed_resource::NONE);
    }
}
