//! The wallpaper of a computer as its picture in "Recent". The one that connects asks for it, so that RustDesk, which knows
//! nothing about it, is never sent one; the other computer answers once per connection, if its owner allows it.

use base::{
    config::keys::OPTION_ENABLE_SHARE_WALLPAPER,
    message_proto::{Message, Misc},
};
use hbb_common::{
    allow_err,
    anyhow::anyhow,
    config::{option2bool, Config},
    log, ResultType,
};
use std::{fs, io::Cursor, path::PathBuf, sync::Arc, time::UNIX_EPOCH};

const FOLDER: &str = "norvex-wallpapers";
const WIDTH: u32 = 480;
const HEIGHT: u32 = 360;
const JPEG_QUALITY: u8 = 80;
const MAX_FILE: u64 = 64 * 1024 * 1024;
const MAX_FILE_SIDE: u32 = 16384;
const MAX_RECEIVED: usize = 512 * 1024;

fn message(set: impl FnOnce(&mut Misc)) -> Message {
    let mut misc = Misc::new();
    set(&mut misc);
    let mut msg = Message::new();
    msg.set_misc(misc);
    msg
}

pub fn request() -> Message {
    message(|m| m.set_norvex_wallpaper_request(true))
}

/// Answers a request. An empty picture says that there is none to show, and the other side forgets the one it had.
pub fn send(tx: crate::server::Sender) {
    std::thread::spawn(move || {
        let picture = if option2bool(
            OPTION_ENABLE_SHARE_WALLPAPER,
            &Config::get_option(OPTION_ENABLE_SHARE_WALLPAPER),
        ) {
            own_picture().unwrap_or_else(|err| {
                log::info!("No wallpaper to share: {err}");
                Vec::new()
            })
        } else {
            Vec::new()
        };
        let msg = message(|m| m.set_norvex_wallpaper(picture.into()));
        allow_err!(tx.send((hbb_common::tokio::time::Instant::now(), Arc::new(msg))));
    });
}

fn own_picture() -> ResultType<Vec<u8>> {
    #[cfg(windows)]
    let file = crate::platform::windows::as_session_user(read_wallpaper)?;
    #[cfg(not(windows))]
    let file = Vec::new();
    if file.is_empty() {
        return Ok(file);
    }
    shrink(&file, MAX_FILE_SIDE)
}

/// The file on the desktop of the user whose registry is `user`; empty if it is a plain colour.
#[cfg(windows)]
fn read_wallpaper(user: winreg::RegKey) -> ResultType<Vec<u8>> {
    let path: String = user
        .open_subkey("Control Panel\\Desktop")?
        .get_value("WallPaper")?;
    if path.is_empty() {
        return Ok(Vec::new());
    }
    if fs::metadata(&path)?.len() > MAX_FILE {
        return Err(anyhow!("the file is too big"));
    }
    Ok(fs::read(&path)?)
}

/// A small JPEG of the picture, whatever its format was.
fn shrink(data: &[u8], max_side: u32) -> ResultType<Vec<u8>> {
    let mut reader = image::io::Reader::new(Cursor::new(data)).with_guessed_format()?;
    let mut limits = image::io::Limits::default();
    limits.max_image_width = Some(max_side);
    limits.max_image_height = Some(max_side);
    reader.limits(limits);
    let mut picture = reader.decode()?;
    if picture.width() > WIDTH || picture.height() > HEIGHT {
        picture = picture.thumbnail(WIDTH, HEIGHT);
    }
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY)
        .encode_image(&picture.to_rgb8())?;
    Ok(jpeg)
}

/// Keeps the picture of the computer `id`. It comes from outside, so what is saved is not what arrived but our own copy of it.
pub fn receive(id: String, picture: bytes::Bytes) {
    std::thread::spawn(move || {
        if picture.is_empty() {
            remove(&id);
        } else if let Err(err) = save(&id, &picture) {
            log::warn!("The wallpaper of the other computer was not saved: {err}");
            return;
        }
        #[cfg(feature = "flutter")]
        crate::flutter_ffi::main_load_recent_peers();
    });
}

fn save(id: &str, picture: &[u8]) -> ResultType<()> {
    let file = file_of(id).ok_or_else(|| anyhow!("no file name for this ID"))?;
    if picture.len() > MAX_RECEIVED {
        return Err(anyhow!("it is too big"));
    }
    let picture = shrink(picture, WIDTH.max(HEIGHT))?;
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    Ok(fs::write(file, picture)?)
}

pub fn remove(id: &str) {
    if let Some(file) = file_of(id).filter(|file| file.exists()) {
        allow_err!(fs::remove_file(file));
    }
}

/// When the picture of the computer `id` was saved and where it is, as `<milliseconds>|<path>`; empty if there is none.
pub fn picture_of(id: &str) -> String {
    let Some(file) = file_of(id) else {
        return String::new();
    };
    let Some(saved) = fs::metadata(&file)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
    else {
        return String::new();
    };
    format!("{}|{}", saved.as_millis(), file.display())
}

fn file_of(id: &str) -> Option<PathBuf> {
    let name = file_name(id)?;
    Some(Config::path(FOLDER).join(name))
}

/// An ID can be an address typed by hand, with characters a file name cannot have.
fn file_name(id: &str) -> Option<String> {
    if id.is_empty() || id.len() > 100 {
        return None;
    }
    let hex: String = id.bytes().map(|b| format!("{b:02x}")).collect();
    Some(format!("{hex}.jpg"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut data = Cursor::new(Vec::new());
        image::DynamicImage::new_rgba8(width, height)
            .write_to(&mut data, image::ImageOutputFormat::Png)
            .unwrap();
        data.into_inner()
    }

    #[test]
    fn a_wallpaper_becomes_a_small_jpeg_of_the_same_shape() {
        let jpeg = shrink(&png(1920, 1080), MAX_FILE_SIDE).unwrap();
        let picture = image::load_from_memory_with_format(&jpeg, image::ImageFormat::Jpeg).unwrap();
        assert_eq!((picture.width(), picture.height()), (480, 270));
        assert!(jpeg.len() < MAX_RECEIVED);
    }

    #[test]
    fn what_is_not_a_small_picture_is_not_accepted_from_outside() {
        assert!(shrink(b"not a picture", 480).is_err());
        assert!(shrink(&png(1920, 1080), 480).is_err());
    }

    #[test]
    #[cfg(windows)]
    fn the_service_finds_the_wallpaper_of_the_user() {
        use crate::platform::windows as platform;
        use winreg::{enums::HKEY_CURRENT_USER, RegKey};

        let Some(session) = platform::get_current_process_session_id() else {
            return;
        };
        // a machine nobody has signed in to, like a build server, has no desktop to look at
        if platform::get_user_token(session, true).is_null() {
            return;
        }
        let path = |user: RegKey| -> ResultType<String> {
            Ok(user
                .open_subkey("Control Panel\\Desktop")?
                .get_value("WallPaper")?)
        };
        let expected = path(RegKey::predef(HKEY_CURRENT_USER)).unwrap();
        assert_eq!(platform::impersonating_user_of(session, path).unwrap(), expected);
        if fs::metadata(&expected).is_ok() {
            let file = platform::impersonating_user_of(session, read_wallpaper).unwrap();
            assert!(!shrink(&file, MAX_FILE_SIDE).unwrap().is_empty());
        }
    }

    #[test]
    fn an_id_never_leaves_the_folder() {
        assert_eq!(file_name("12").as_deref(), Some("3132.jpg"));
        let name = file_name("..\\..\\a:/b").unwrap();
        assert!(name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.'));
        assert_eq!(name.matches('.').count(), 1);
        assert!(file_name("").is_none());
    }
}
