use std::io::{Cursor, Read};
use std::path::PathBuf;
use tauri::ipc::{InvokeBody, Request, Response};

const WIDTH: u32 = 1120;
const HEIGHT: u32 = 620;
const MAX_BYTES: usize = 4 * 1024 * 1024;

fn background_path() -> PathBuf {
    crate::paths::data_dir().join("custom-background.png")
}

#[tauri::command]
pub async fn get_custom_background() -> Result<Response, String> {
    let bytes = match std::fs::File::open(background_path()) {
        Ok(file) => {
            let mut bytes = Vec::new();
            file.take((MAX_BYTES + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(|error| error.to_string())?;
            if bytes.len() > MAX_BYTES {
                return Err("Invalid background image size".into());
            }
            bytes
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(error.to_string()),
    };
    Ok(Response::new(bytes))
}

#[tauri::command]
pub async fn set_custom_background(request: Request<'_>) -> Result<(), String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("Expected binary PNG image".into());
    };
    if bytes.is_empty() || bytes.len() > MAX_BYTES {
        return Err("Invalid background image size".into());
    }
    let reader =
        || image::ImageReader::with_format(Cursor::new(bytes.as_slice()), image::ImageFormat::Png);
    if reader()
        .into_dimensions()
        .map_err(|error| error.to_string())?
        != (WIDTH, HEIGHT)
    {
        return Err("Invalid background image dimensions".into());
    }
    reader().decode().map_err(|error| error.to_string())?;
    crate::json_storage::write_atomic(&background_path(), bytes)
}

#[tauri::command]
pub async fn reset_custom_background() -> Result<(), String> {
    match std::fs::remove_file(background_path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}
