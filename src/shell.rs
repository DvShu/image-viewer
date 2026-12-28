//! Platform shell actions behind the title-bar buttons: open in an editor,
//! print, delete, open with another app, and reveal in the file manager.

use std::path::Path;

use crate::i18n::tr;

#[derive(Debug)]
pub(crate) enum ShellError {
    /// The user dismissed the dialog. The UI stays quiet about this.
    Cancelled,
    /// The platform cannot perform this action.
    ///
    /// Only the non-Windows implementation reports it, so Windows builds see
    /// no constructor for the variant.
    #[cfg_attr(windows, allow(dead_code))]
    Unsupported,
    /// The action failed; the message is ready for the status bar.
    Failed(String),
}

pub(crate) type ShellResult = Result<(), ShellError>;

/// Native window handle for shell calls that take an owner window.
#[cfg(windows)]
pub(crate) fn window_hwnd(window: &gpui_kit::Window) -> isize {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    // GPUI's inherent `Window::window_handle` returns its own id, so call the
    // trait method explicitly to reach the native handle.
    HasWindowHandle::window_handle(window)
        .ok()
        .and_then(|handle| match handle.as_raw() {
            RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
            _ => None,
        })
        .unwrap_or(0)
}

#[cfg(not(windows))]
pub(crate) fn window_hwnd(_window: &gpui_kit::Window) -> isize {
    0
}

pub(crate) fn edit_label() -> &'static str {
    if cfg!(windows) {
        tr("用画图编辑", "使用小畫家編輯", "Edit in Paint")
    } else {
        tr(
            "在外部编辑器中打开",
            "在外部編輯器中開啟",
            "Open in an external editor",
        )
    }
}

pub(crate) fn edit(path: &Path) -> Result<Option<std::process::Child>, ShellError> {
    imp::edit(path)
}

#[cfg(windows)]
pub(crate) fn print_image(path: &Path) -> ShellResult {
    imp::print_image(path)
}

/// Move the image to the Recycle Bin where the platform supports it.
pub(crate) fn delete(hwnd: isize, path: &Path) -> ShellResult {
    imp::delete(hwnd, path)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum OpenWith {
    Explorer,
    Photos,
    Other,
}

pub(crate) fn open_with(target: OpenWith, hwnd: isize, path: &Path) -> ShellResult {
    match target {
        OpenWith::Explorer => imp::reveal(path),
        #[cfg(windows)]
        OpenWith::Photos => imp::photos(hwnd, path),
        #[cfg(not(windows))]
        OpenWith::Photos => Err(ShellError::Unsupported),
        OpenWith::Other => imp::open_with(hwnd, path),
    }
}

pub(crate) fn paint_exit_message() -> &'static str {
    #[cfg(windows)]
    if imp::low_integrity() {
        return imp::restricted_launch();
    }
    tr(
        "画图启动异常，请在「打开方式」中选择其它应用。",
        "小畫家啟動異常，請在「開啟方式」中選擇其他應用程式。",
        "Paint exited unexpectedly. Choose another app under Open with.",
    )
}

/// Use the original decoded BGRA frame for offline OCR.
#[cfg(windows)]
pub(crate) fn recognize_text(bgra: &[u8], width: u32, height: u32) -> Result<String, String> {
    use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::DataWriter;
    use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};

    // This runs on a background thread. Balance each successful RoInitialize
    // on that same thread after releasing the WinRT objects.
    unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.map_err(|error| error.to_string())?;
    let read = || -> windows::core::Result<String> {
        let engine = OcrEngine::TryCreateFromUserProfileLanguages()?;
        let max = OcrEngine::MaxImageDimension()?;
        // Scale large images to the engine limit and give small UI text more pixels.
        // Resampling operates on the four channels independently, preserving BGRA.
        let scale = (128. / width.min(height) as f32)
            .clamp(1., 3.)
            .min(max as f32 / width.max(height) as f32);
        let resized;
        let (bgra, width, height) = if scale != 1. {
            let source = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(width, height, bgra)
                .ok_or_else(|| {
                    windows::core::Error::from(windows::Win32::Foundation::E_INVALIDARG)
                })?;
            resized = image::imageops::resize(
                &source,
                (width as f32 * scale).round().max(1.) as u32,
                (height as f32 * scale).round().max(1.) as u32,
                image::imageops::FilterType::Triangle,
            );
            (
                resized.as_raw().as_slice(),
                resized.width(),
                resized.height(),
            )
        } else {
            (bgra, width, height)
        };
        let writer = DataWriter::new()?;
        writer.WriteBytes(bgra)?;
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
            &writer.DetachBuffer()?,
            BitmapPixelFormat::Bgra8,
            width as i32,
            height as i32,
        )?;
        let result = engine.RecognizeAsync(&bitmap)?.join()?;
        Ok(result.Text()?.to_string())
    };
    let result = read();
    unsafe { RoUninitialize() };
    result.map_err(|error| error.to_string())
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::path::PathBuf;

    use windows::core::HSTRING;
    use windows_sys::Win32::UI::Shell::{
        FO_DELETE, FOF_ALLOWUNDO, FOF_NOERRORUI, ILCreateFromPathW, ILFree, OAIF_EXEC, OPENASINFO,
        SEE_MASK_FLAG_NO_UI, SHELLEXECUTEINFOW, SHFILEOPSTRUCTW, SHFileOperationW,
        SHOpenFolderAndSelectItems, SHOpenWithDialog, ShellExecuteExW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    /// `HRESULT_FROM_WIN32(ERROR_CANCELLED)`: the user backed out of a dialog.
    const E_CANCELLED: u32 = 0x8007_04C7;

    fn wide(path: &Path) -> Vec<u16> {
        path.as_os_str().encode_wide().chain(Some(0)).collect()
    }

    fn failed(message: impl Into<String>) -> ShellError {
        ShellError::Failed(message.into())
    }

    // A low-integrity build directory can also restrict the viewer and its
    // children. Only diagnose on failure, never change the token or file ACL.
    pub(super) fn low_integrity() -> bool {
        use windows_sys::Win32::{
            Foundation::CloseHandle,
            Security::{
                GetSidSubAuthority, GetTokenInformation, SECURITY_MAX_SID_SIZE,
                TOKEN_MANDATORY_LABEL, TOKEN_QUERY, TokenIntegrityLevel,
            },
            System::{
                SystemServices::SECURITY_MANDATORY_MEDIUM_RID,
                Threading::{GetCurrentProcess, OpenProcessToken},
            },
        };

        #[repr(C)]
        struct Label {
            header: TOKEN_MANDATORY_LABEL,
            sid: [u8; SECURITY_MAX_SID_SIZE as usize],
        }
        let mut token = std::ptr::null_mut();
        let mut label = std::mem::MaybeUninit::<Label>::uninit();
        let mut len = 0;
        unsafe {
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return false;
            }
            let ok = GetTokenInformation(
                token,
                TokenIntegrityLevel,
                label.as_mut_ptr().cast(),
                size_of::<Label>() as u32,
                &mut len,
            );
            CloseHandle(token);
            // Windows returns a mandatory SID (S-1-16-RID) inside the buffer.
            ok != 0
                && *GetSidSubAuthority((*label.as_ptr()).header.Label.Sid, 0)
                    < SECURITY_MANDATORY_MEDIUM_RID as u32
        }
    }

    pub(super) fn restricted_launch() -> &'static str {
        tr(
            "查看器运行受限。请安装应用，或将 ZIP 解压到普通用户目录后运行。",
            "檢視器執行受限。請安裝應用程式，或將 ZIP 解壓縮到一般使用者資料夾後執行。",
            "Viewer is running with low integrity. Install it or extract the ZIP into a regular user folder.",
        )
    }

    fn launch_error(message: impl Into<String>) -> ShellError {
        if low_integrity() {
            failed(restricted_launch())
        } else {
            failed(message)
        }
    }

    fn paint_command(path: &Path) -> std::process::Command {
        // Use packaged Paint's alias or classic Paint. The default handler for
        // an image may be the viewer itself.
        let paint = std::env::var_os("LOCALAPPDATA")
            .map(|dir| PathBuf::from(dir).join(r"Microsoft\WindowsApps\mspaint.exe"))
            .filter(|alias| alias.symlink_metadata().is_ok())
            .or_else(|| {
                std::env::var_os("SystemRoot")
                    .map(|dir| PathBuf::from(dir).join(r"System32\mspaint.exe"))
            })
            .unwrap_or_else(|| PathBuf::from("mspaint.exe"));
        let mut command = std::process::Command::new(paint);
        command.arg(crate::catalog::display_path(path));
        command
    }

    #[test]
    fn paint_gets_the_original_filename_as_a_single_argument() {
        let file = Path::new(r"\\?\D:\照片\夏天 & 冬天.png");
        let command = paint_command(file);
        assert!(Path::new(command.get_program()).ends_with("mspaint.exe"));
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            [std::ffi::OsStr::new(r"D:\照片\夏天 & 冬天.png")]
        );
    }

    pub(super) fn edit(path: &Path) -> Result<Option<std::process::Child>, ShellError> {
        paint_command(path).spawn().map(Some).map_err(|error| {
            launch_error(format!(
                "{} ({error})",
                tr("无法启动画图", "無法啟動小畫家", "Could not start Paint")
            ))
        })
    }

    // Use Explorer's image class explicitly. A file extension's default "print"
    // command could be missing (e.g. WebP) or send a job without confirmation.
    fn photo_wizard_registered(class: windows_sys::Win32::System::Registry::HKEY) -> bool {
        use windows_sys::Win32::System::Registry::{RRF_RT_REG_SZ, RegGetValueW};
        use windows_sys::core::w;

        let mut target = [0u16; 39];
        let mut size = size_of_val(&target) as u32;
        let status = unsafe {
            RegGetValueW(
                class,
                w!(r"shell\print\DropTarget"),
                w!("Clsid"),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                target.as_mut_ptr().cast(),
                &mut size,
            )
        };
        status == 0 && is_photo_wizard(&target)
    }

    fn is_photo_wizard(target: &[u16]) -> bool {
        // CLSID_PrintPhotosDropTarget, the Windows Photo Printing Wizard.
        String::from_utf16_lossy(target.strip_suffix(&[0]).unwrap_or(target))
            .eq_ignore_ascii_case("{60fd46de-f830-4894-a628-6fa81bc0190d}")
    }

    pub(super) fn print_image(path: &Path) -> ShellResult {
        use windows_sys::Win32::{
            Foundation::ERROR_CANCELLED,
            System::Registry::{HKEY_CLASSES_ROOT, KEY_READ, RegCloseKey, RegOpenKeyExW},
            UI::Shell::{SEE_MASK_ASYNCOK, SEE_MASK_CLASSKEY},
        };
        use windows_sys::core::w;

        let unavailable = || {
            launch_error(tr(
                "无法使用 Windows「打印图片」向导。请在「打开方式」中选择系统照片应用。",
                "無法使用 Windows「列印圖片」精靈。請在「開啟方式」中選擇系統相片應用程式。",
                "Windows Print Pictures is unavailable. Open the image in Windows Photos instead.",
            ))
        };
        let file = HSTRING::from(crate::catalog::display_path(path));
        let mut class = std::ptr::null_mut();
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CLASSES_ROOT,
                w!(r"SystemFileAssociations\image"),
                0,
                KEY_READ,
                &mut class,
            )
        };
        if status != 0 {
            return Err(unavailable());
        }
        // No owner, printer name, output handle or completion callback. The
        // shell owns the wizard and any subsequent printing or cancellation.
        let mut info = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_CLASSKEY | SEE_MASK_ASYNCOK | SEE_MASK_FLAG_NO_UI,
            hkeyClass: class,
            lpVerb: w!("print"),
            lpFile: file.as_ptr(),
            nShow: SW_SHOWNORMAL,
            ..Default::default()
        };
        let result = if !photo_wizard_registered(class) {
            Err(unavailable())
        } else if unsafe { ShellExecuteExW(&mut info) } == 0 {
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() == Some(ERROR_CANCELLED as i32) {
                Err(ShellError::Cancelled)
            } else {
                Err(unavailable())
            }
        } else {
            Ok(())
        };
        unsafe { RegCloseKey(class) };
        result
    }

    #[test]
    fn print_requires_the_windows_photo_wizard() {
        let mut wizard: Vec<u16> = "{60FD46DE-F830-4894-A628-6FA81BC0190D}\0"
            .encode_utf16()
            .collect();
        assert!(is_photo_wizard(&wizard));
        wizard[1] = u16::from(b'0');
        assert!(!is_photo_wizard(&wizard));
        assert!(!is_photo_wizard(&[]));
    }

    pub(super) fn delete(hwnd: isize, path: &Path) -> ShellResult {
        let mut from = wide(path);
        from.push(0); // SHFileOperationW wants a double-null-terminated list.
        let mut operation = SHFILEOPSTRUCTW {
            hwnd: hwnd as *mut c_void,
            wFunc: FO_DELETE,
            pFrom: from.as_ptr(),
            pTo: std::ptr::null(),
            fFlags: (FOF_ALLOWUNDO | FOF_NOERRORUI) as u16,
            fAnyOperationsAborted: 0,
            hNameMappings: std::ptr::null_mut(),
            lpszProgressTitle: std::ptr::null(),
        };
        let code = unsafe { SHFileOperationW(&mut operation) };
        if operation.fAnyOperationsAborted != 0 {
            return Err(ShellError::Cancelled);
        }
        if code != 0 {
            return Err(failed(format!(
                "{} ({code})",
                tr("无法删除图片", "無法刪除圖片", "Could not delete the image")
            )));
        }
        Ok(())
    }

    pub(super) fn open_with(hwnd: isize, path: &Path) -> ShellResult {
        let file = wide(Path::new(&crate::catalog::display_path(path)));
        let info = OPENASINFO {
            pcszFile: file.as_ptr(),
            pcszClass: std::ptr::null(),
            oaifInFlags: OAIF_EXEC,
        };
        let code = unsafe { SHOpenWithDialog(hwnd as *mut c_void, &info) };
        if code < 0 {
            return Err(if code as u32 == E_CANCELLED {
                ShellError::Cancelled
            } else {
                launch_error(format!(
                    "{} (0x{:08X})",
                    tr(
                        "无法打开「打开方式」对话框",
                        "無法開啟「開啟方式」對話框",
                        "Could not open the Open with dialog"
                    ),
                    code as u32
                ))
            });
        }
        Ok(())
    }

    fn photos_uri(path: &Path) -> String {
        use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
        // The viewer itself may be the default image app. Target the registered
        // Photos protocol and pass the entire filename as one query value.
        let path = crate::catalog::display_path(path);
        format!(
            "ms-photos:viewer?fileName={}",
            utf8_percent_encode(&path, NON_ALPHANUMERIC)
        )
    }

    pub(super) fn photos(hwnd: isize, path: &Path) -> ShellResult {
        let uri = HSTRING::from(photos_uri(path));
        let mut info = SHELLEXECUTEINFOW {
            cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_FLAG_NO_UI,
            hwnd: hwnd as *mut c_void,
            lpFile: uri.as_ptr(),
            nShow: SW_SHOWNORMAL,
            ..Default::default()
        };
        if unsafe { ShellExecuteExW(&mut info) } == 0 {
            let error = std::io::Error::last_os_error();
            return Err(launch_error(format!(
                "{} ({error})",
                tr(
                    "无法打开系统「照片」，请检查是否已安装或选择其它应用。",
                    "無法開啟系統「相片」，請檢查是否已安裝或選擇其他應用程式。",
                    "Could not open Windows Photos. Check that it is installed or choose another app.",
                )
            )));
        }
        Ok(())
    }

    #[test]
    fn photos_gets_one_encoded_absolute_filename() {
        for (source, expected) in [
            (r"\\?\D:\图片\a & b+#%1.png", r"D:\图片\a & b+#%1.png"),
            (r"\\?\UNC\host\share\照片.jpg", r"\\host\share\照片.jpg"),
        ] {
            let uri = photos_uri(Path::new(source));
            let arg = uri.strip_prefix("ms-photos:viewer?fileName=").unwrap();
            assert!(!arg.contains([' ', '&', '+', '#', '?']));
            assert_eq!(
                percent_encoding::percent_decode_str(arg)
                    .decode_utf8()
                    .unwrap(),
                expected
            );
        }
    }

    pub(super) fn reveal(path: &Path) -> ShellResult {
        // Passing the file's item ID selects it without parsing Explorer switches.
        let file = HSTRING::from(crate::catalog::display_path(path));
        unsafe {
            let item = ILCreateFromPathW(file.as_ptr());
            if !item.is_null() {
                let result = SHOpenFolderAndSelectItems(item, 0, std::ptr::null(), 0);
                ILFree(item);
                if result >= 0 {
                    return Ok(());
                }
            }
        }
        Err(launch_error(tr(
            "无法在文件夹中显示",
            "無法在資料夾中顯示",
            "Could not reveal the image in its folder",
        )))
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    use std::process::Command;

    fn open(path: &Path) -> ShellResult {
        #[cfg(target_os = "macos")]
        let mut command = Command::new("open");
        #[cfg(not(target_os = "macos"))]
        let mut command = Command::new("xdg-open");
        command.arg(path);
        command
            .status()
            .map_err(|error| ShellError::Failed(error.to_string()))
            .map(|_| ())
    }

    pub(super) fn edit(path: &Path) -> Result<Option<std::process::Child>, ShellError> {
        open(path).map(|_| None)
    }

    pub(super) fn delete(_hwnd: isize, path: &Path) -> ShellResult {
        std::fs::remove_file(path).map_err(|error| ShellError::Failed(error.to_string()))
    }

    pub(super) fn open_with(_hwnd: isize, _path: &Path) -> ShellResult {
        Err(ShellError::Unsupported)
    }

    pub(super) fn reveal(path: &Path) -> ShellResult {
        open(path.parent().unwrap_or(path))
    }
}
