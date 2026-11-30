use std::fs;
use std::path::Path;

#[tauri::command]
fn save_export(filename: String, data: Vec<u8>) -> Result<bool, String> {
    let ext = Path::new(&filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let mut dialog = rfd::FileDialog::new().set_file_name(&filename);
    if !ext.is_empty() {
        let label = match ext.as_str() {
            "cube" => "3D LUT File",
            "png" => "PNG Image",
            "jpg" | "jpeg" => "JPEG Image",
            "webp" => "WebP Image",
            "json" => "CopyGrade Preset",
            _ => "Export File",
        };
        dialog = dialog.add_filter(label, &[ext.as_str()]);
    }

    if let Some(path) = dialog.save_file() {
        fs::write(&path, &data).map_err(|e| format!("Failed to save file: {e}"))?;
        Ok(true)
    } else {
        Ok(false)
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![save_export])
        .run(tauri::generate_context!())
        .expect("error while running CopyGrade");
}
